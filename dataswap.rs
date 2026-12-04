//! Private fork, not upstream: byte strings in the title's data, watched or
//! exchanged as the data is read (`DARNER_DATA_SWAPS=<file>`, else a
//! `data-swaps.txt` beside the program; off without either). What the rules
//! found goes to `<file>.log` as well as to the run's log.
//!
//! The title names its characters and their parts by a 32-bit hash of the
//! lower-case name, and its definition files hold those hashes as plain
//! little-endian words once a request is inflated. Exchanging two of them
//! in the definitions, as they pass through `dstorage`, makes the title
//! build one character where it asked for the other, with no change to the
//! package on disk and none to the title's code. (2026-11-30: `packs.rpf`
//! holds the definitions that name `player_jason`, `player_lucia` and
//! `cs_vicki`; found by inflating its streams.)
//!
//! The file, one rule a line (`#` starts a comment):
//!
//! ```text
//! watch   <archive> <offset> <value>          log where the value is read
//! replace <archive> <offset> <old> <new>      old becomes new
//! swap    <archive> <offset> <a> <b>          a becomes b and b becomes a
//! ```
//!
//! `<archive>` is the end of the title's path, lower case (`packs.rpf`), or
//! `*` for every source, memory included. `<offset>` is the request's offset
//! in that file in hex, or `*`. A value is `name:<text>` (the hash of the
//! name), `hash:<8 hex digits>` (that hash) or `hex:<bytes>` (bytes as they
//! lie in the file). Both sides of a rule must be of one length.
//!
//! shortcut: a value that straddles two requests (the title's files come in
//! 64 KiB pieces) is not seen.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// How many of a rule's requests are logged; the rest are counted only.
const LOGGED: u64 = 400;

struct Rule {
    /// Its line in the file, for the log.
    line: usize,
    /// The rule as written.
    text: String,
    archive: String,
    offset: Option<u64>,
    /// What to find and what to write there (a watch writes nothing).
    pairs: Vec<(Vec<u8>, Vec<u8>)>,
    watch: bool,
    /// Requests it has matched something in.
    requests: AtomicU64,
}

impl Rule {
    fn covers(&self, path: &str, offset: u64) -> bool {
        (self.archive == "*" || (!path.is_empty() && path.ends_with(&self.archive)))
            && self.offset.is_none_or(|o| o == offset)
    }
}

/// The title's name hash (Jenkins one-at-a-time over the lower-case name).
pub(crate) fn name_hash(name: &str) -> u32 {
    let mut h = 0u32;
    for b in name.bytes() {
        h = h.wrapping_add(u32::from(b.to_ascii_lowercase()));
        h = h.wrapping_add(h << 10);
        h ^= h >> 6;
    }
    h = h.wrapping_add(h << 3);
    h ^= h >> 11;
    h.wrapping_add(h << 15)
}

fn value(token: &str) -> Result<Vec<u8>, String> {
    if let Some(name) = token.strip_prefix("name:") {
        return Ok(name_hash(name).to_le_bytes().to_vec());
    }
    if let Some(hash) = token.strip_prefix("hash:") {
        return u32::from_str_radix(hash.trim_start_matches("0x"), 16)
            .map(|h| h.to_le_bytes().to_vec())
            .map_err(|e| format!("{token}: {e}"));
    }
    let hex = token.strip_prefix("hex:").unwrap_or(token);
    if hex.is_empty() || hex.len() % 2 != 0 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(format!("{token}: not a whole number of bytes in hex"));
    }
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).map_err(|e| format!("{token}: {e}")))
        .collect()
}

fn parse(text: &str) -> (Vec<Rule>, Vec<String>) {
    let (mut rules, mut refused) = (Vec::new(), Vec::new());
    for (number, line) in text.lines().enumerate() {
        let line = line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        let rule = (|| -> Result<Rule, String> {
            let (kind, wanted) = match parts[0] {
                "watch" => ("watch", 4),
                "replace" => ("replace", 5),
                "swap" => ("swap", 5),
                other => return Err(format!("{other}: not watch, replace or swap")),
            };
            if parts.len() != wanted {
                return Err(format!("{kind} takes {} fields", wanted - 1));
            }
            let offset = match parts[2] {
                "*" => None,
                hex => Some(
                    u64::from_str_radix(hex.trim_start_matches("0x"), 16)
                        .map_err(|e| format!("offset {hex}: {e}"))?,
                ),
            };
            let a = value(parts[3])?;
            let pairs = match kind {
                "watch" => vec![(a.clone(), a)],
                _ => {
                    let b = value(parts[4])?;
                    if a.len() != b.len() {
                        return Err("the two values differ in length".into());
                    }
                    if a == b {
                        return Err("the two values are the same".into());
                    }
                    if kind == "swap" {
                        vec![(a.clone(), b.clone()), (b, a)]
                    } else {
                        vec![(a, b)]
                    }
                }
            };
            Ok(Rule {
                line: number + 1,
                text: line.to_owned(),
                archive: parts[1].to_ascii_lowercase(),
                offset,
                pairs,
                watch: kind == "watch",
                requests: AtomicU64::new(0),
            })
        })();
        match rule {
            Ok(rule) => rules.push(rule),
            Err(why) => refused.push(format!("line {}: {why}", number + 1)),
        }
    }
    (rules, refused)
}

/// The rules file: what `DARNER_DATA_SWAPS` names, else `data-swaps.txt`
/// beside the program if there is one (a launcher that passes on only its
/// own variables still gets the swaps that way).
fn rules_file() -> Option<std::path::PathBuf> {
    if let Some(file) = std::env::var_os("DARNER_DATA_SWAPS").filter(|f| !f.is_empty()) {
        return Some(file.into());
    }
    let beside = std::env::current_exe().ok()?.parent()?.join("data-swaps.txt");
    beside.is_file().then_some(beside)
}

/// A log of our own beside the rules file (`<file>.log`, begun anew at each
/// start): what the rules were and where they found something. The run's
/// log has the same lines at info, which a launcher may have turned off.
static NOTES: OnceLock<Option<std::sync::Mutex<std::fs::File>>> = OnceLock::new();

/// Whether there are rules (read at the first call).
pub(crate) fn active() -> bool {
    !rules().is_empty()
}

pub(crate) fn note(text: std::fmt::Arguments) {
    use std::io::Write;
    if let Some(Some(notes)) = NOTES.get() {
        let mut notes = notes.lock().unwrap_or_else(|e| e.into_inner());
        let _ = writeln!(notes, "{text}");
    }
}

fn rules() -> &'static [Rule] {
    static RULES: OnceLock<Vec<Rule>> = OnceLock::new();
    RULES.get_or_init(|| {
        let Some(file) = rules_file() else {
            return Vec::new();
        };
        let mut log = file.clone().into_os_string();
        log.push(".log");
        let _ = NOTES.set(std::fs::File::create(&log).ok().map(std::sync::Mutex::new));
        let text = match std::fs::read_to_string(&file) {
            Ok(text) => text,
            Err(error) => {
                tracing::warn!(file = %file.display(), %error, "data swaps: the file cannot be read, so none are made (DARNER_DATA_SWAPS)");
                note(format_args!("cannot read {}: {error}", file.display()));
                return Vec::new();
            }
        };
        let (rules, refused) = parse(&text);
        for why in &refused {
            tracing::warn!("data swaps: {why}: left out");
            note(format_args!("left out: {why}"));
        }
        tracing::info!(file = %file.display(), rules = rules.len(), refused = refused.len(), "data swaps (DARNER_DATA_SWAPS)");
        note(format_args!("rules from {}: {} read, {} left out", file.display(), rules.len(), refused.len()));
        for rule in &rules {
            tracing::info!(line = rule.line, "data swaps: {}", rule.text);
            note(format_args!("rule at line {}: {}", rule.line, rule.text));
        }
        rules
    })
}

/// Applies the rules that cover this request to its bytes, in place.
/// `path` is the title's path of the source file, empty for memory.
pub(crate) fn apply(path: &str, offset: u64, out: &mut [u8]) {
    let rules = rules();
    if rules.is_empty() {
        return;
    }
    let lower = path.to_ascii_lowercase();
    apply_rules(rules, &lower, offset, out);
}

fn apply_rules(rules: &[Rule], path: &str, offset: u64, out: &mut [u8]) {
    let active: Vec<&Rule> = rules.iter().filter(|r| r.covers(path, offset)).collect();
    if active.is_empty() {
        return;
    }
    let mut found: Vec<(u32, usize)> = vec![(0, 0); active.len()];
    // The watches first, over the bytes as the title's file has them; then
    // the rules that write. A watch takes nothing from a rule that writes.
    for watching in [true, false] {
        let mut starts = [false; 256];
        for rule in active.iter().filter(|r| r.watch == watching) {
            for (find, _) in &rule.pairs {
                starts[usize::from(find[0])] = true;
            }
        }
        let mut at = 0;
        'bytes: while at < out.len() {
            if starts[usize::from(out[at])] {
                for (k, rule) in active.iter().enumerate() {
                    if rule.watch != watching {
                        continue;
                    }
                    for (find, write) in &rule.pairs {
                        if out[at..].starts_with(find) {
                            if found[k].0 == 0 {
                                found[k].1 = at;
                            }
                            found[k].0 += 1;
                            if watching {
                                // Other watches may want these bytes too.
                                break;
                            }
                            out[at..at + write.len()].copy_from_slice(write);
                            // What was written is not looked at again, so a
                            // swap does not undo itself.
                            at += find.len();
                            continue 'bytes;
                        }
                    }
                }
            }
            at += 1;
        }
    }
    for (rule, (count, first)) in active.iter().zip(found) {
        if count == 0 {
            continue;
        }
        let nth = rule.requests.fetch_add(1, Relaxed);
        if nth < LOGGED {
            note(format_args!(
                "{} line {} in {} at {offset:#x}: {count} time(s), first at +{first:#x} of {} bytes that start {:02x?}",
                if rule.watch { "seen" } else { "made" },
                rule.line,
                if path.is_empty() { "(memory)" } else { path },
                out.len(),
                &out[..out.len().min(4)],
            ));
            tracing::info!(
                line = rule.line,
                path,
                offset = format_args!("{offset:#x}"),
                bytes = out.len(),
                count,
                first = format_args!("{first:#x}"),
                starts = format_args!("{:02x?}", &out[..out.len().min(4)]),
                "data swaps: {}",
                if rule.watch { "seen" } else { "made" }
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_hash_is_the_titles() {
        // Three the runtime already carries (`mousehook`).
        assert_eq!(name_hash("hud_quick_select"), 0x2c79_0e9c);
        assert_eq!(name_hash("pause_menu"), 0x01c4_6ad2);
        assert_eq!(name_hash("Shop_Menu"), 0x4ce0_2008);
    }

    #[test]
    fn rules_are_read_and_bad_lines_are_named() {
        let (rules, refused) = parse(
            "# a comment\n\
             watch packs.rpf * name:pause_menu\n\
             swap PACKS.RPF 11cf55000 hash:00000001 hash:00000002  # both ways\n\
             replace * * hex:aabb hex:ccdd\n\
             replace * * hex:aabb hex:cc\n\
             bogus a b c\n",
        );
        assert_eq!(rules.len(), 3);
        assert_eq!(refused.len(), 2, "{refused:?}");
        assert!(rules[0].watch && rules[0].offset.is_none());
        assert_eq!((rules[1].archive.as_str(), rules[1].offset), ("packs.rpf", Some(0x11c_f55_000)));
        assert_eq!(rules[1].pairs.len(), 2);
    }

    #[test]
    fn a_swap_goes_both_ways_once_and_a_watch_changes_nothing() {
        // The watch of the same value stands before the swap and takes nothing from it.
        let (rules, _) = parse(
            "watch * * hash:00000001\n\
             swap packs.rpf * hash:00000001 hash:00000002\n\
             watch * * hex:ff\n\
             replace other.rpf * hex:09 hex:08\n",
        );
        let mut bytes = [1, 0, 0, 0, 9, 2, 0, 0, 0, 0xff, 1, 0, 0, 0];
        apply_rules(&rules, r"g:\packs.rpf", 0x40, &mut bytes);
        assert_eq!(bytes, [2, 0, 0, 0, 9, 1, 0, 0, 0, 0xff, 2, 0, 0, 0]);
        assert_eq!(rules[0].requests.load(Relaxed), 1);
        assert_eq!(rules[1].requests.load(Relaxed), 1);
        assert_eq!(rules[2].requests.load(Relaxed), 1);
        assert_eq!(rules[3].requests.load(Relaxed), 0);
        // Memory has no path: only `*` covers it, here a watch.
        let mut memory = [1, 0, 0, 0];
        apply_rules(&rules, "", 0, &mut memory);
        assert_eq!(memory, [1, 0, 0, 0]);
        assert_eq!(rules[0].requests.load(Relaxed), 2);
    }

    #[test]
    fn an_offset_picks_one_request() {
        let (rules, _) = parse("replace packs.rpf 1000 hex:01 hex:02\n");
        let mut bytes = [1];
        apply_rules(&rules, r"g:\packs.rpf", 0x2000, &mut bytes);
        assert_eq!(bytes, [1]);
        apply_rules(&rules, r"g:\packs.rpf", 0x1000, &mut bytes);
        assert_eq!(bytes, [2]);
    }
}
