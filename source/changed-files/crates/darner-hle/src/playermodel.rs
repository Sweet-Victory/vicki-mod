//! Private fork, not upstream: the player's character in another model's
//! look, or built from another model. Build 1.0.2.1; RVAs from the preferred
//! base `0x140000000`. What a ped looks like is its look (an appearance: a
//! look's id and the hash a model's outfits are filed under), NOT its model:
//! seen on 2026-12-02, when a Lucia built from `cs_vicki`'s model still
//! looked like Lucia, because the save's look was put on her. Nothing is
//! hooked unless `DARNER_PLAYER_MODEL` or `DARNER_PLAYER_MODEL_DEFAULT` is
//! set at the start. Two methods:
//!
//! 1. "Lucia wears" (`DARNER_LUCIA_WEARS=<model>`, e.g. `cs_vicki`), the one
//!    in use. Lucia's model is left as the title has it, and every ped of
//!    Lucia's model is dressed in the other model's look: the appearance
//!    handed over is replaced at the entries of `0x140dc3fb0` (builds a ped
//!    dressed) and `0x142778520` (dresses a ped that exists). Every kind of
//!    appearance is replaced (the save's outfit is not an "ordinary" one).
//!    The look's files are asked for with `0x145bafa20`, and again in every
//!    session (without that a new game's Lucia was invisible). A change of
//!    `DARNER_PLAYER_LOOK` (the F1 menu's VICKI LOOK) takes the new look
//!    and asks the title to dress the player at once through `0x1419e4e60`.
//!    Seen working by the owner from a new game's opening scene on,
//!    2026-12-02.
//! 2. The swap, kept as a fallback. `DARNER_PLAYER_MODEL=<model name>`
//!    (`off`: the title's own) is the F1 menu's PLAY AS;
//!    `DARNER_PLAYER_MODEL_DEFAULT=<model name>` is what a launcher asks
//!    for while the menu has said nothing. After a change of PLAY AS or of
//!    VICKI LOOK (or, with `DARNER_PLAYER_AUTO=1`, when the player has been
//!    Lucia for 20 s), once the menu is closed and the player is on foot,
//!    the player's ped is destroyed with `0x1424a6640` and made anew from
//!    the model asked for, where it stood, by the title's make-the-player
//!    routine. This is done at the title's every-frame removal of peds (the
//!    call at `0x1421f1fe4`); `DARNER_PLAYER_SWITCH=0` turns it off. Carried
//!    over: Lucia's definition values into the model's record
//!    (`DARNER_PLAYER_LIKE`), Lucia's key into it so that the title takes
//!    the ped for a lead (`DARNER_PLAYER_LEAD`), the old ped's story marks,
//!    and the character's spawn object, which is bound to the new ped (else
//!    it makes a second Lucia).
//!
//! What the kept code relies on, read from the title's code on 2026-12-01:
//!
//! * `0x1426738d0(position, model key)` makes the player's ped when there
//!   is none (and only moves the one there is). It resolves the key, asks
//!   for the model's files (a wait without a limit) and has the ped built
//!   as the local player (`0x14ab56e38`). For a key its lookup does not
//!   find it stops at a breakpoint of its own (`0x142673bdc`), which is why
//!   the key is looked up here first. If no player comes of a swapped key,
//!   the swap is given up and the routine called again with the title's own.
//! * A model key is 64 bits. The map from key to model number is a count
//!   at `0x1476d5cd4` and that many 0x58-byte buckets from `0x1476d5cd8`:
//!   entries at `+4`, keys (u64) at `+8`, numbers (u32, low 22 bits) at
//!   `+0x18`, and at `+0x24`/`+0x28` a list of numbers the lookup refuses.
//!   A model's record: a bitmap of the numbers in use at `[0x1476d5cc0]`,
//!   the records' pointers at `[0x1476d5c98]`, a stride at `0x1476d5ca0`. A
//!   record keeps its own key at `+0x60`; the low three bits of its byte at
//!   `+0x99` are its type (6: a ped's); bit 3 of its byte at `+0x84` says
//!   its files are loaded.
//! * A key is not made from the model's name by any hash tried: it is a
//!   number the title's data gives each model. The leads' keys stand in the
//!   title's code, and `cs_vicki`'s was read from the definitions in
//!   `packs.rpf` ([`KNOWN`]). A model that is not in [`KNOWN`] is looked for
//!   by the hash of its name, in the key and in the models' records.
//!
//! Tried and dropped on 2026-12-02 (the details are in
//! `C:\VIctory\research\play-as-vicky.md`): a hook on the title's key lookup
//! and Lucia's stored model number overwritten ("no Lucia"), editing a
//! look's outfit record (VICKI HIDE), and looks put together by the title's
//! composer. An earlier trigger on `0x142362d70` does not run every frame.
//!
//! What was found goes to the run's log and, when `DARNER_PLAYER_MODEL_LOG`
//! names a file, to that file.

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};

use darner_loader::callhook::{self, Regs};

use crate::modules::dataswap::name_hash;

const PREFERRED: usize = 0x1_4000_0000;
const CREATE_PLAYER: usize = 0x0267_38d0;
/// `push rsi; push rdi; push rbx; sub rsp, 0x1c0`.
const CREATE_PLAYER_PROLOGUE: [u8; 10] = [0x56, 0x57, 0x53, 0x48, 0x81, 0xEC, 0xC0, 0x01, 0x00, 0x00];
const LOCAL_PLAYER: usize = 0x0ab5_6e38;
/// Destroys the player's ped: `push rsi; push rdi; sub rsp, 0x28; mov rsi, rcx; call ..`.
const DESTROY_PLAYER: usize = 0x024a_6640;
const DESTROY_PLAYER_BYTES: [u8; 10] = [0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0x48, 0x89, 0xCE, 0xE8];
const PED_POSITION: usize = 0x70;

/// Where the title keeps its models (see the module).
#[derive(Clone, Copy)]
struct Layout {
    map_count: usize,
    map_buckets: usize,
    in_use: usize,
    records: usize,
    stride: usize,
}

const LAYOUT: Layout = Layout {
    map_count: 0x076d_5cd4,
    map_buckets: 0x076d_5cd8,
    in_use: 0x076d_5cc0,
    records: 0x076d_5c98,
    stride: 0x076d_5ca0,
};
const BUCKET: usize = 0x58;
const NO_MODEL: u32 = 0x3f_ffff;
const RECORD_KEY: usize = 0x60;
/// Bit 3 of this byte of a record: the model's files are loaded (see [`fits`]).
const RECORD_LOADED: usize = 0x84;
const LOADED: u8 = 8;
/// The make-the-player routine takes this float of the new model's record from the height it
/// is given before it places the ped (`0x142673a68`).
const RECORD_HEIGHT: usize = 0x38;
/// The record's type in the low three bits of this byte: 6 a ped's (`0x145b56120`), 5 a vehicle's.
const RECORD_TYPE: usize = 0x99;
const TYPE_PED: u8 = 6;
/// How much of a record is searched for a name's hash.
const RECORD_SEARCHED: usize = 0x200;
/// The two entries of the leads' models: the object at `[[this] + 0x20]`, from `+0x390`.
const LEADS_HOLDER: usize = 0x0abb_eef0;
const LEADS: usize = 0x390;

static BASE: AtomicUsize = AtomicUsize::new(0);
static AFTER: AtomicUsize = AtomicUsize::new(0);
/// Set when a swapped model left the title without a player: no more swaps until the menu
/// asks anew.
static GIVEN_UP: AtomicBool = AtomicBool::new(false);
/// The key the title last passed to its make-the-player routine itself.
static TITLES_KEY: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// Set while we call the title's routines ourselves.
static SWITCHING: AtomicBool = AtomicBool::new(false);
/// Set when a change of the player's model is owed (see `due`).
static DUE: AtomicBool = AtomicBool::new(false);
/// Set once it has been said why an owed change waits.
static NOTED: AtomicBool = AtomicBool::new(false);
/// The choice last acted on (`None`: not looked at yet).
static CHOICE: std::sync::Mutex<Option<Option<String>>> = std::sync::Mutex::new(None);

/// Reads of the title's memory that fail instead of faulting.
mod mem {
    use std::ffi::c_void;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn ReadProcessMemory(process: *mut c_void, base: *const c_void, buffer: *mut c_void, size: usize, read: *mut usize) -> i32;
        fn GetCurrentProcess() -> *mut c_void;
    }

    pub(super) fn bytes(address: usize, out: &mut [u8]) -> bool {
        if address < 0x1_0000 {
            return false;
        }
        let mut read = 0;
        // SAFETY: our own process, a buffer of ours of that size; an unreadable
        // address makes the call fail.
        let ok = unsafe {
            ReadProcessMemory(GetCurrentProcess(), address as *const c_void, out.as_mut_ptr().cast(), out.len(), &mut read)
        };
        ok != 0 && read == out.len()
    }

    pub(super) fn u8(address: usize) -> Option<u8> {
        let mut b = [0; 1];
        bytes(address, &mut b).then(|| b[0])
    }

    pub(super) fn u16(address: usize) -> Option<u16> {
        let mut b = [0; 2];
        bytes(address, &mut b).then(|| u16::from_le_bytes(b))
    }

    pub(super) fn u32(address: usize) -> Option<u32> {
        let mut b = [0; 4];
        bytes(address, &mut b).then(|| u32::from_le_bytes(b))
    }

    pub(super) fn u64(address: usize) -> Option<u64> {
        let mut b = [0; 8];
        bytes(address, &mut b).then(|| u64::from_le_bytes(b))
    }
}

fn say(text: std::fmt::Arguments) {
    use std::io::Write;
    tracing::info!("player model: {text}");
    if let Some(file) = std::env::var_os("DARNER_PLAYER_MODEL_LOG")
        && let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(file)
    {
        let _ = writeln!(file, "{text}");
    }
}

/// The model asked for now: the F1 menu's (it changes this run's environment), else the
/// launcher's.
fn wanted() -> Option<String> {
    let set = |var: &str| std::env::var(var).ok().map(|v| v.trim().to_ascii_lowercase()).filter(|v| !v.is_empty());
    let name = set("DARNER_PLAYER_MODEL").or_else(|| set("DARNER_PLAYER_MODEL_DEFAULT"))?;
    (!matches!(name.as_str(), "0" | "off")).then_some(name)
}

/// Whether the launcher or the menu's saved choice asks for the hook at all.
fn asked_for() -> bool {
    ["DARNER_PLAYER_MODEL", "DARNER_PLAYER_MODEL_DEFAULT"].iter().any(|var| std::env::var_os(var).is_some_and(|v| !v.is_empty()))
}

/// A model the title knows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Model {
    key: u64,
    number: u32,
    record: usize,
    /// On the list of its bucket that the lookup refuses.
    refused: bool,
}

fn record_of(base: usize, layout: Layout, number: u32) -> Option<usize> {
    if number == NO_MODEL {
        return None;
    }
    let in_use = mem::u64(base + layout.in_use)? as usize;
    if mem::u8(in_use + (number >> 3) as usize)? >> (number & 7) & 1 == 0 {
        return None;
    }
    let records = mem::u64(base + layout.records)? as usize;
    let stride = mem::u32(base + layout.stride)? as usize;
    if records == 0 {
        return None;
    }
    let record = mem::u64(records + number as usize * stride)? as usize;
    (record != 0).then_some(record)
}

/// The model numbers a bucket's lookups refuse.
fn refused_of(bucket: usize) -> Vec<u32> {
    match (mem::u32(bucket + 0x24), mem::u64(bucket + 0x28)) {
        (Some(n), Some(list)) => (0..(n as usize).min(1 << 12)).filter_map(|i| mem::u32(list as usize + i * 4)).map(|n| n & NO_MODEL).collect(),
        _ => Vec::new(),
    }
}

/// The model of `key`, the way the title's own lookup goes through its map.
fn lookup(base: usize, layout: Layout, key: u64) -> Option<Model> {
    let buckets = u64::from(mem::u32(base + layout.map_count)?);
    if key == 0 || buckets == 0 {
        return None;
    }
    let bucket = base + layout.map_buckets + (key % buckets) as usize * BUCKET;
    let entries = (mem::u32(bucket + 4)? as usize).min(1 << 20);
    let (keys, numbers) = (mem::u64(bucket + 8)? as usize, mem::u64(bucket + 0x18)? as usize);
    let at = (0..entries).find(|&i| mem::u64(keys + i * 8) == Some(key))?;
    let number = mem::u32(numbers + at * 4)? & NO_MODEL;
    let record = record_of(base, layout, number)?;
    Some(Model { key, number, record, refused: refused_of(bucket).contains(&number) })
}

/// Whether the title can build the player from `model`: a ped's, and not refused. With, for
/// the log, the byte that holds its "files loaded" bit and its type. The loaded bit is NOT
/// asked for: the make-the-player routine loads the model's files itself after the lookup, and
/// only then tests that bit (an independent reading of the title's code on 2026-12-01 found
/// the bit set and cleared by the record's load and unload methods; an earlier version of
/// this took it for "a ped's model" and would have refused every model not yet in memory).
fn fits(model: Model) -> (bool, u8, u8) {
    let loaded = mem::u8(model.record + RECORD_LOADED).unwrap_or(0);
    let of_type = mem::u8(model.record + RECORD_TYPE).unwrap_or(0) & 7;
    (of_type == TYPE_PED && !model.refused && model.key != 0, loaded, of_type)
}

/// A ped's place as the title keeps it at `ped + 0x70`, turned into a place in the world:
/// x and y are kept within a 32 m cell, with the two cell numbers as 16-bit integers in the
/// last four bytes (the title's `0x144dc3790` does the same sum). z is as it is.
fn world_place(stored: &[u8; 16]) -> [f32; 3] {
    let float = |at: usize| f32::from_le_bytes([stored[at], stored[at + 1], stored[at + 2], stored[at + 3]]);
    let cell = |at: usize| f32::from(i16::from_le_bytes([stored[at], stored[at + 1]]));
    [float(0) + 32.0 * cell(12), float(4) + 32.0 * cell(14), float(8)]
}

/// Every model in the title's map.
fn models(base: usize, layout: Layout) -> Vec<Model> {
    let mut all = Vec::new();
    let Some(buckets) = mem::u32(base + layout.map_count) else {
        return all;
    };
    for b in 0..(buckets as usize).min(1 << 16) {
        let bucket = base + layout.map_buckets + b * BUCKET;
        let (Some(entries), Some(keys), Some(numbers)) = (mem::u32(bucket + 4), mem::u64(bucket + 8), mem::u64(bucket + 0x18)) else {
            continue;
        };
        let refused = refused_of(bucket);
        for i in 0..(entries as usize).min(1 << 20) {
            let (Some(key), Some(number)) = (mem::u64(keys as usize + i * 8), mem::u32(numbers as usize + i * 4)) else {
                break;
            };
            let number = number & NO_MODEL;
            if let Some(record) = record_of(base, layout, number) {
                all.push(Model { key, number, record, refused: refused.contains(&number) });
            }
        }
    }
    all
}

/// Where a model's record holds the 32-bit hash of the model's name: in itself, or in what one
/// of its pointers leads to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    /// At this offset of the record.
    In(usize),
    /// At the second offset of what the pointer at the first offset of the record leads to.
    Through(usize, usize),
}

/// How much of a record is searched for pointers, and how much of what each leads to.
const POINTERS_SEARCHED: usize = 0x100;
const POINTED_SEARCHED: usize = 0x40;

fn offsets_of(bytes: &[u8], hash: u32) -> impl Iterator<Item = usize> + '_ {
    (0..bytes.len().saturating_sub(3)).step_by(4).filter(move |&o| u32::from_le_bytes([bytes[o], bytes[o + 1], bytes[o + 2], bytes[o + 3]]) == hash)
}

/// Where in `record` the 32-bit value `hash` lies (4-byte steps).
fn places_of(record: usize, hash: u32) -> Vec<Place> {
    let mut bytes = [0u8; RECORD_SEARCHED];
    if !mem::bytes(record, &mut bytes) {
        return Vec::new();
    }
    let mut places: Vec<Place> = offsets_of(&bytes, hash).map(Place::In).collect();
    for at in (0..POINTERS_SEARCHED).step_by(8) {
        let pointer = u64::from_le_bytes(bytes[at..at + 8].try_into().unwrap_or([0; 8]));
        if pointer < 0x1_0000 || pointer >> 47 != 0 || pointer & 3 != 0 {
            continue;
        }
        let mut pointed = [0u8; POINTED_SEARCHED];
        if mem::bytes(pointer as usize, &mut pointed) {
            places.extend(offsets_of(&pointed, hash).map(|o| Place::Through(at, o)));
        }
    }
    places
}

/// Whether `record` holds `hash` at `place`.
fn holds(record: usize, place: Place, hash: u32) -> bool {
    match place {
        Place::In(at) => mem::u32(record + at) == Some(hash),
        Place::Through(at, then) => mem::u64(record + at).is_some_and(|p| p >= 0x1_0000 && p >> 47 == 0 && mem::u32(p as usize + then) == Some(hash)),
    }
}

/// `len` bytes at `address` as hex, for the log: only with `DARNER_PLAYER_MODEL_DETAIL=1`
/// (these are the title's own records as they lie in memory, wanted while the feature is new).
fn hex(address: usize, len: usize) -> String {
    if std::env::var_os("DARNER_PLAYER_MODEL_DETAIL").is_none_or(|v| v != "1") {
        return "(left out; DARNER_PLAYER_MODEL_DETAIL=1 writes it)".into();
    }
    let mut bytes = vec![0u8; len];
    if !mem::bytes(address, &mut bytes) {
        return "(unreadable)".into();
    }
    bytes.chunks(4).map(|c| c.iter().map(|b| format!("{b:02x}")).collect::<String>()).collect::<Vec<_>>().join(" ")
}

/// Models whose keys are known (see the module): names as the menu and the launcher give them.
const KNOWN: &[(&str, u64)] = &[
    ("cs_vicki", 0x6307_3d1e_e4a0_783a),
    ("vicki", 0x6307_3d1e_e4a0_783a),
    ("player_jason", 0xfbf1_dae4_1545_b75d),
    ("jason", 0xfbf1_dae4_1545_b75d),
    ("player_lucia", 0x6b13_b6b4_3f95_9856),
    ("lucia", 0x6b13_b6b4_3f95_9856),
];
/// The 32-bit hashes of the names of the two leads' models, as their definitions have them
/// beside their keys (they are not the hashes of `player_jason` and `player_lucia`, which name
/// the characters).
const LEADS_MODEL_NAMES: [u32; 2] = [0xae24_49ef, 0xe472_b687];

/// What `name` asks for: a model's name, `hash:<8 hex digits>` of a name, or `key:<hex>`.
enum Asked {
    Hash(u32),
    Key(u64),
}

fn asked(name: &str) -> Asked {
    if let Some(&(_, key)) = KNOWN.iter().find(|(known, _)| *known == name) {
        return Asked::Key(key);
    }
    if let Some(key) = name.strip_prefix("key:").and_then(|k| u64::from_str_radix(k.trim_start_matches("0x"), 16).ok()) {
        return Asked::Key(key);
    }
    if let Some(hash) = name.strip_prefix("hash:").and_then(|h| u32::from_str_radix(h.trim_start_matches("0x"), 16).ok()) {
        return Asked::Hash(hash);
    }
    Asked::Hash(name_hash(name))
}

/// The models whose key is `hash` or carries it in one of its halves.
fn by_key(all: &[Model], hash: u32) -> Vec<Model> {
    let whole: Vec<Model> = all.iter().filter(|m| m.key as u32 == hash && (m.key >> 32 == 0 || (m.key >> 32) as u32 == hash)).copied().collect();
    if !whole.is_empty() {
        return whole;
    }
    all.iter().filter(|m| m.key as u32 == hash || (m.key >> 32) as u32 == hash).copied().collect()
}

/// The model `name` in the title's map, with what was learnt on the way for the log. `given`
/// is the key the title asked for itself.
fn find(base: usize, layout: Layout, given: u64, name: &str) -> (Option<Model>, Vec<String>) {
    let mut notes = Vec::new();
    let own = lookup(base, layout, given);
    match own {
        Some(own) => notes.push(format!(
            "the title asked for key {given:#018x}: model {} with its record at {:#x} (its own key there: {:#018x}, type {}, files loaded now: {})",
            own.number,
            own.record,
            mem::u64(own.record + RECORD_KEY).unwrap_or(0),
            mem::u8(own.record + RECORD_TYPE).unwrap_or(0) & 7,
            mem::u8(own.record + RECORD_LOADED).unwrap_or(0) & LOADED != 0,
        )),
        None => notes.push(format!("the title asked for key {given:#018x}, which is not in its map")),
    }
    let hash = match asked(name) {
        Asked::Key(key) => {
            let found = lookup(base, layout, key);
            notes.push(format!("asked for by key {key:#018x}: {}", if found.is_some() { "there" } else { "not in the map" }));
            // For the record: where its name's hash lies in its record, and the leads' in theirs.
            if let Some(m) = found {
                notes.push(format!("its record begins: {}", hex(m.record, 0x100)));
                notes.push(format!("its name's hash {:#010x} lies at {:x?} of its record", name_hash(name), places_of(m.record, name_hash(name))));
            }
            if let Some(own) = own {
                notes.push(format!("the title's own model record begins: {}", hex(own.record, 0x100)));
            }
            return (found, notes);
        }
        Asked::Hash(hash) => hash,
    };
    // No key known for it: every model of the map is looked at.
    let all = models(base, layout);
    notes.push(format!("{} models in the title's map", all.len()));
    // A key that is the name's hash, or carries it in one of its halves.
    let mut found = by_key(&all, hash);
    if !found.is_empty() {
        notes.push(format!("{name}'s hash {hash:#010x} is in the key itself: {:#018x}", found[0].key));
    }
    // Where a record holds its name's hash: learnt from the title's own model.
    let places: Vec<Place> = own
        .map(|own| {
            [LEADS_MODEL_NAMES[0], LEADS_MODEL_NAMES[1], name_hash("player_jason"), name_hash("player_lucia")]
                .iter()
                .flat_map(|&lead| places_of(own.record, lead))
                .collect()
        })
        .unwrap_or_default();
    notes.push(format!("a lead's name hash lies at {places:x?} of the title's own model record"));
    if let Some(own) = own {
        notes.push(format!("the title's own model record begins: {}", hex(own.record, 0x100)));
    }
    if found.is_empty() && !places.is_empty() {
        found = all.iter().filter(|m| places.iter().any(|&p| holds(m.record, p, hash))).copied().collect();
    }
    if found.is_empty() {
        // Not where the leads keep theirs: anywhere in the record's first part, or one pointer on.
        found = all.iter().filter(|m| !places_of(m.record, hash).is_empty()).copied().collect();
        if let Some(m) = found.first() {
            notes.push(format!("{name}'s hash {hash:#010x} lies at {:x?} of the record of model {}", places_of(m.record, hash), m.number));
        }
    }
    if found.is_empty() {
        notes.push(format!("no model's key or record holds {name}'s hash {hash:#010x}"));
        // A few of the map's own, to see what a key and a record look like.
        for m in all.iter().take(3) {
            notes.push(format!("for comparison, model {} key {:#018x} record: {}", m.number, m.key, hex(m.record, 0x80)));
        }
    } else if found.len() > 1 {
        notes.push(format!("{} records hold {name}'s hash; the first is taken: {:?}", found.len(), found.iter().map(|m| m.number).collect::<Vec<_>>()));
    }
    (found.first().copied(), notes)
}

struct Call {
    ret: u64,
    position: u64,
    /// The key the title passed.
    given: u64,
    swapped: bool,
}

thread_local! {
    static CALLS: RefCell<Vec<Call>> = const { RefCell::new(Vec::new()) };
}

fn local_player(base: usize) -> u64 {
    mem::u64(base + LOCAL_PLAYER).unwrap_or(0)
}

/// At the entry of the routine that makes the player's ped: `rcx` the position, `rdx` the key.
unsafe extern "C" fn create_entered(regs: *mut Regs) {
    // SAFETY: `callhook`'s saved registers.
    let regs = unsafe { &mut *regs };
    let base = BASE.load(Relaxed);
    let mut call = Call { ret: regs.ret, position: regs.rcx, given: regs.rdx, swapped: false };
    // The title makes the player when a session starts: "Lucia wears" asks for its look's
    // files anew in each.
    if !SWITCHING.load(Relaxed) {
        WEARS_LOADED.store(false, Relaxed);
        if let Ok(mut last) = WEARS_LAST.lock() {
            *last = None;
        }
        if let Ok(mut seen) = AUTO_SEEN.lock() {
            seen.clear();
        }
    }
    if !SWITCHING.load(Relaxed) && call.given != 0 {
        TITLES_KEY.store(call.given, Relaxed);
    }
    let there = local_player(base);
    // The swap as the title makes the player itself is only on when asked for
    // (`DARNER_PLAYER_AT_START=1`): the run of 2026-12-01 01:44 built Vicki this way at the
    // session's start, and the load of the save then put Jason in her place by another route.
    let at_start = std::env::var_os("DARNER_PLAYER_AT_START").is_some_and(|v| v == "1");
    if let Some(name) = wanted().filter(|_| at_start && there == 0 && !GIVEN_UP.load(Relaxed) && !SWITCHING.load(Relaxed)) {
        let (found, notes) = find(base, LAYOUT, call.given, &name);
        // What is being made now is what was asked for, unless the model is not there yet.
        DUE.store(false, Relaxed);
        let decided = found.map(|model| (model, fits(model)));
        if let Some((model, (true, ..))) = decided
            && model.key != call.given
        {
            regs.rdx = model.key;
            call.swapped = true;
        }
        // Written before the title goes on, so that a stop inside its routine has these lines.
        say(format_args!("the title is making the player's ped; {name} is asked for"));
        for note in notes {
            say(format_args!("  {note}"));
        }
        if let Some(holder) = mem::u64(base + LEADS_HOLDER).and_then(|h| mem::u64(h as usize + 0x20)) {
            say(format_args!("  the leads' two entries: {}", hex(holder as usize + LEADS, 0x20)));
        }
        match decided {
            Some((model, (fits, loaded, of_type))) => say(format_args!(
                "  {name}: model {} key {:#018x} record {:#x} type {of_type}, files loaded now: {}{}: {}",
                model.number,
                model.key,
                model.record,
                loaded & LOADED != 0,
                if model.refused { ", on its bucket's refused list" } else { "" },
                if !fits {
                    "left alone (not a ped's model, or the title refuses it)"
                } else if call.swapped {
                    "taken in place of the title's own; the title now loads its files and builds it"
                } else {
                    "it is the title's own"
                },
            )),
            None => {
                // It may come into the map later (the title's data is still being read):
                // looked for again when the change at once is on, and then the ped is made anew.
                NOTED.store(false, Relaxed);
                DUE.store(true, Relaxed);
                say(format_args!("  {name} is not in the title's map yet: the title's own model is built"));
            }
        }
        // The title looks the key up itself next, and stops at a breakpoint of its own if it
        // is not there: looked up once more now that the lines are written.
        if call.swapped && lookup(base, LAYOUT, regs.rdx).is_none() {
            regs.rdx = call.given;
            call.swapped = false;
            say(format_args!("  it went out of the title's map meanwhile: the title's own model is built"));
        }
    } else if wanted().is_some() && !SWITCHING.load(Relaxed) {
        say(format_args!(
            "the title's make-the-player routine was called with key {:#018x}; nothing swapped ({})",
            call.given,
            if there != 0 { "there is a player already, it is only moved" } else { "given up for this run" }
        ));
    }
    CALLS.with(|c| c.borrow_mut().push(call));
    regs.ret = AFTER.load(Relaxed) as u64;
}

/// When that routine returns.
unsafe extern "C" fn create_returned(_rax: u64, slot: *mut u64) {
    let Some(call) = CALLS.with(|c| c.borrow_mut().pop()) else {
        // No return address to go back to: there is no going on.
        say(format_args!("the make-the-player routine returned on a thread that never entered it through the hook: stopping"));
        std::process::abort();
    };
    // SAFETY: `after_code`'s return-address slot on the stack.
    unsafe { *slot = call.ret };
    if !call.swapped {
        return;
    }
    let base = BASE.load(Relaxed);
    let player = local_player(base);
    if player != 0 {
        let record = mem::u64(player as usize + 0x20).unwrap_or(0);
        say(format_args!(
            "  the player's ped is at {player:#x}, its model record at {record:#x} (key {:#018x})",
            mem::u64(record as usize + RECORD_KEY).unwrap_or(0)
        ));
        return;
    }
    // The model could not be built: the title's own, so the game goes on.
    GIVEN_UP.store(true, Relaxed);
    say(format_args!("  no player came of it: given up for this run, the title's own model is built instead"));
    // SAFETY: the routine we hook, with the arguments the title gave it; its
    // position is still in the caller's frame, to which we have not returned.
    let create: unsafe extern "C" fn(u64, u64) = unsafe { std::mem::transmute(base + CREATE_PLAYER) };
    // SAFETY: as above, on the title's own thread.
    unsafe { create(call.position, call.given) };
    say(format_args!("  after the title's own model: the player's ped is at {:#x}", local_player(base)));
}

/// A ped's component 0x12 (what the title's `0x144e59150` returns for its handle).
fn component_of(base: usize, ped: u64) -> Option<usize> {
    let handle = mem::u32(ped as usize + 0x9c)?;
    if handle & 0x003e_0000 != 0x0006_0000 {
        return None;
    }
    let index = (handle & 0x1_ffff) as usize;
    let stride = mem::u32(base + 0x0abb_eecc)? as usize;
    let map = mem::u64(base + 0x0abb_eed8)? as usize;
    let pools = mem::u64(base + 0x0abb_eee8)? as usize;
    if !(0x13..=512).contains(&stride) {
        return None;
    }
    let slot = mem::u16(map + (index * stride + 0x12) * 2)?;
    (slot != 0xffff).then_some(())?;
    Some(mem::u64(pools + 0x120)? as usize + slot as usize * mem::u64(pools + 0x128)? as usize)
}

/// What the title's "is this a story character" test reads of a ped (`0x142465170`: bit 1 of
/// the component's byte `+0x2b`, and the name at `+0x118` of the definition at its `+0x88`;
/// with both Lucia's it gives her animation tag, else a generic one by `+0x148`). The phone's
/// selfie poses are filed under "story ped, female".
#[derive(Clone, Copy, Debug)]
struct Marks {
    flags: u8,
    kind: u32,
    definition: usize,
    name: u32,
}

fn marks_of(base: usize, ped: u64) -> Option<Marks> {
    let component = component_of(base, ped)?;
    let definition = mem::u64(component + 0x88).unwrap_or(0) as usize;
    Some(Marks {
        flags: mem::u8(component + 0x2b)?,
        kind: mem::u32(component + 0x148).unwrap_or(0),
        definition,
        name: if definition >= 0x1_0000 { mem::u32(definition + 0x118).unwrap_or(0) } else { 0 },
    })
}

/// Gives the new ped the story-character marks the old one had. `DARNER_PLAYER_STORY=0`: not.
fn story_marks(base: usize, old: Option<Marks>, ped: u64) {
    let new = marks_of(base, ped);
    say(format_args!("  story marks of the ped that was there: {old:x?}; of the new ped: {new:x?}"));
    let (Some(old), Some(new), Some(component)) = (old, new, component_of(base, ped)) else {
        return;
    };
    if std::env::var_os("DARNER_PLAYER_STORY").is_some_and(|v| v == "0") {
        return;
    }
    if old.flags & 2 != 0 && new.flags & 2 == 0 {
        // SAFETY: the new ped's own component, read just now, on the title's own thread.
        unsafe { ((component + 0x2b) as *mut u8).write(new.flags | 2) };
        say(format_args!("  bit 1 of the new ped's component byte +0x2b set"));
    }
    if old.name != 0 && new.name != old.name && new.definition >= 0x1_0000 {
        // SAFETY: the definition the new ped's component points at, read just now.
        unsafe { ((new.definition + 0x118) as *mut u32).write_unaligned(old.name) };
        say(format_args!("  the name at +0x118 of the new ped's definition {:#x}: {:08x} -> {:08x}", new.definition, new.name, old.name));
    }
}

/// The spawn object of the character that `ped` is the body of, when it holds `ped` as its
/// ped. Read from the title's code on 2026-12-02 by a reader, not run before this: a ped's
/// component 0x12 (the title's `0x144e59150`) has at `+0x58` a pointer to the character's id;
/// `0x145168730(id)` gives the character's instance, whose `+0x38` is its spawn object;
/// `0x144fdec90(object)` gives the ped its handle at `+0x1b0` stands for. When that ped is
/// gone, the object's update has a new one made from the model number at `+0x30`: the second
/// Lucia seen beside the player after the swap.
fn spawn_object_of(base: usize, ped: u64) -> Option<usize> {
    let handle = mem::u32(ped as usize + 0x9c)?;
    if handle & 0x003e_0000 != 0x0006_0000 {
        return None;
    }
    let index = (handle & 0x1_ffff) as usize;
    let stride = mem::u32(base + 0x0abb_eecc)? as usize;
    let map = mem::u64(base + 0x0abb_eed8)? as usize;
    let pools = mem::u64(base + 0x0abb_eee8)? as usize;
    if !(0x13..=512).contains(&stride) {
        return None;
    }
    let slot = mem::u16(map + (index * stride + 0x12) * 2)?;
    if slot == 0xffff {
        return None;
    }
    let component = mem::u64(pools + 0x120)? as usize + slot as usize * mem::u64(pools + 0x128)? as usize;
    let id = mem::u32(mem::u64(component + 0x58).filter(|p| *p >= 0x1_0000)? as usize)?;
    // SAFETY: two of the title's own lookups, each with the one argument it takes, on the
    // title's own thread.
    let (instance_of, ped_of): (unsafe extern "C" fn(u32) -> u64, unsafe extern "C" fn(u64) -> u64) =
        unsafe { (std::mem::transmute(base + 0x0516_8730), std::mem::transmute(base + 0x04fd_ec90)) };
    // SAFETY: as above.
    let instance = unsafe { instance_of(id) };
    let object = mem::u64(instance as usize + 0x38).filter(|o| *o >= 0x1_0000)? as usize;
    // SAFETY: as above.
    let owned = unsafe { ped_of(object as u64) } == ped;
    say(format_args!(
        "  the character {id:#010x}: instance {instance:#x}, spawn object {object:#x} (model number {:#x}, state {}, ped handle {:#010x}); the player's ped is its ped: {owned}",
        mem::u32(object + 0x30).unwrap_or(0),
        mem::u32(object + 0xf0).unwrap_or(0),
        mem::u32(object + 0x1b0).unwrap_or(0)
    ));
    owned.then_some(object)
}

/// Has the spawn object take `ped` for its ped: the handle of `ped` (its index in the ped
/// pool at `[0x14abb6918]` and the pool's mark for that slot, as `0x140587761` tests it) is
/// written to the object's `+0x1b0`. `DARNER_PLAYER_OWNER`: `bind` (the default); `none`
/// writes "no model" to its `+0x30` instead, so that it asks for no ped at all; `off`.
fn bind_spawn_object(base: usize, object: usize, ped: u64) {
    let mode = std::env::var("DARNER_PLAYER_OWNER").map(|v| v.trim().to_ascii_lowercase()).unwrap_or_else(|_| "bind".into());
    match mode.as_str() {
        "bind" => {
            let handle = (|| {
                let pool = mem::u64(base + 0x0abb_6918)? as usize;
                let (first, size) = (mem::u64(pool)?, u64::from(mem::u32(pool + 8)?));
                if size == 0 || ped < first {
                    return None;
                }
                let index = (ped - first) / size;
                let mark = mem::u32(mem::u64(pool + 0x28)? as usize + index as usize * 4)?;
                Some((mark & 0x07fe_0000) | (index as u32 & 0x1_ffff))
            })();
            match handle {
                Some(handle) => {
                    // SAFETY: the title's spawn object, read just now, on the title's own thread.
                    unsafe { ((object + 0x1b0) as *mut u32).write_unaligned(handle) };
                    say(format_args!("  the spawn object at {object:#x} now has the new ped as its ped (handle {handle:#010x})"));
                }
                None => say(format_args!("  the new ped's handle could not be made: the spawn object is left as it is")),
            }
        }
        "none" => {
            // SAFETY: as above.
            unsafe { ((object + 0x30) as *mut u32).write_unaligned(NO_MODEL) };
            say(format_args!("  the spawn object at {object:#x} now asks for no ped"));
        }
        _ => {}
    }
}

/// The record whose key we have overwritten with a lead's, and the key it had (see [`pass_as_lead`]).
static PASSED: std::sync::Mutex<Option<(usize, u64)>> = std::sync::Mutex::new(None);

/// Gives the record its own key back.
fn own_key_back() {
    if let Some((record, key)) = PASSED.lock().unwrap_or_else(|e| e.into_inner()).take()
        && mem::u64(record + RECORD_KEY).is_some()
    {
        // SAFETY: the title's model record, readable just now, on the title's own thread.
        unsafe { ((record + RECORD_KEY) as *mut u64).write_unaligned(key) };
        say(format_args!("  the model record at {record:#x} has its own key {key:#018x} again"));
    }
}

/// The key a ped's model record had before we overwrote it, else the key it has.
fn true_key(record: usize) -> Option<u64> {
    match *PASSED.lock().unwrap_or_else(|e| e.into_inner()) {
        Some((passed, key)) if passed == record => Some(key),
        _ => mem::u64(record + RECORD_KEY),
    }
}

/// Has the title take the player's new ped for a lead: the title asks "is this Jason or
/// Lucia" mostly by the key in the ped's model record (`[[ped + 0x20] + 0x60]` against two
/// constants; about 80 places), so Lucia's key is written there. `DARNER_PLAYER_LEAD`:
/// `lucia` (the default), `jason`, `off`. The title's map from key to model is not touched,
/// so the model is still found by its own key. Seen by the user on 2026-12-01: as Vicki the
/// phone's poses and expressions were not offered.
fn pass_as_lead(record: usize, own: u64) {
    let lead = std::env::var("DARNER_PLAYER_LEAD").map(|v| v.trim().to_ascii_lowercase()).unwrap_or_else(|_| "lucia".into());
    let key = match lead.as_str() {
        "lucia" => KNOWN[4].1,
        "jason" => KNOWN[2].1,
        _ => return,
    };
    if own == KNOWN[2].1 || own == KNOWN[4].1 || mem::u64(record + RECORD_KEY) != Some(own) {
        return;
    }
    // SAFETY: the title's model record, read just now, on the title's own thread.
    unsafe { ((record + RECORD_KEY) as *mut u64).write_unaligned(key) };
    *PASSED.lock().unwrap_or_else(|e| e.into_inner()) = Some((record, own));
    say(format_args!("  the title is to take her for {lead}: key {key:#018x} written to the model record at {record:#x}"));
}

/// Members of the ped definitions in which `cs_vicki`'s record and Lucia's differ, as
/// (hers, Lucia's): read from the two records in `packs.rpf` on 2026-12-02 (pieces
/// `0x11d20a720` and `0x11d20f050`). The first twelve are the character's name, its sets of
/// animations and behaviour, and its scale; the rest are members whose use is not known. Left
/// out: the key, the model's name (`+8`, `+0xc`, `+0x20`) and two flag words.
const LIKE_LUCIA: [(u32, u32); 20] = [
    (0x4847_b903, 0x2fe5_af54), // +0x18
    (0x8806_5327, 0x2fe5_af54), // +0x50
    (0x8543_9f41, 0x2fe5_af54), // +0x54, +0x58
    (0x0000_0000, 0x44a6_ed03), // +0x5c
    (0x3ab4_abb3, 0xdf83_b9af), // +0x68
    (0xe4df_46d5, 0x4a7f_0e41), // +0x78
    (0xa122_f760, 0x0d71_14c9), // +0x7c
    (0xe13a_265e, 0xe350_f485), // +0x80
    (0x802c_604d, 0x1f1b_ec15), // +0xac
    (0x0000_0000, 0xd058_819f), // +0xe8
    (0xe71c_90bb, 0x2fe5_af54), // +0x174
    (0x3f80_0000, 0x3f71_26e9), // +0x13c, the scale: 1.0 and 0.942
    (0xf9bb_3b8a, 0x36b9_c7ed), // +0x24
    (0xee41_9864, 0xff5e_c45f), // +0xb8
    (0xb849_cc12, 0xff5e_c45f), // +0xbc
    (0x8b79_6800, 0xad2e_a32e), // +0xc8
    (0x674a_4a31, 0xff31_a8c6), // +0xe4
    (0x048c_2602, 0xbaca_8ef9), // +0x100
    (0xe20f_9b90, 0x329a_704e), // +0x104
    (0x4591_d546, 0x78eb_62c2), // +0x108
];
/// How many of [`LIKE_LUCIA`] `DARNER_PLAYER_LIKE=lucia` takes; `lucia-all` takes all.
const LIKE_LUCIA_KNOWN: usize = 12;
static LIKENED: AtomicBool = AtomicBool::new(false);

/// Gives the model record `record` Lucia's settings before the player is built from it:
/// wherever, at the same offset, it holds one of its own values of [`LIKE_LUCIA`] and
/// Lucia's record in memory holds Lucia's, Lucia's is written. Where the title keeps a
/// definition's members in a model record is not known, so they are found by their values;
/// what was found is logged. Once a run; `DARNER_PLAYER_LIKE`: `lucia` (the default),
/// `lucia-all`, `off`.
fn like_lucia(base: usize, record: usize) {
    let mode = std::env::var("DARNER_PLAYER_LIKE").map(|v| v.trim().to_ascii_lowercase()).unwrap_or_else(|_| "lucia".into());
    let pairs = match mode.as_str() {
        "lucia" => &LIKE_LUCIA[..LIKE_LUCIA_KNOWN],
        "lucia-all" => &LIKE_LUCIA[..],
        _ => return,
    };
    if LIKENED.swap(true, Relaxed) {
        return;
    }
    let Some(lucia) = lookup(base, LAYOUT, KNOWN[4].1) else {
        say(format_args!("  Lucia's model is not in the title's map: her settings are not copied"));
        return;
    };
    let mut written = Vec::new();
    for at in (0..0x400).step_by(4) {
        // The key and what follows it are the model's own.
        if (RECORD_KEY..RECORD_KEY + 0x10).contains(&at) {
            continue;
        }
        let (Some(hers), Some(lucias)) = (mem::u32(record + at), mem::u32(lucia.record + at)) else {
            break;
        };
        // The two members Lucia has and she has not (`+0x5c`, and `+0xe8`, the combat info
        // `Player_Lucia`) are taken wherever Lucia's record holds them: hers did not hold 0
        // there in memory (seen 2026-12-02: 11 places copied, these two not, and as Vicki the
        // player could grab but not punch).
        let lucias_only = matches!(lucias, 0x44a6_ed03 | 0xd058_819f);
        if hers != lucias && (lucias_only || pairs.contains(&(hers, lucias))) {
            // SAFETY: the title's model record, read just now, on the title's own thread.
            unsafe { ((record + at) as *mut u32).write_unaligned(lucias) };
            written.push(format!("+{at:#x}: {hers:08x} -> {lucias:08x}"));
        }
    }
    say(format_args!("  Lucia's settings copied to the model record at {record:#x} ({mode}): {} places: {}", written.len(), written.join(", ")));
}

/// The player's ped that was last seen to be Lucia's, and since when.
static SEEN_LUCIA: std::sync::Mutex<Option<(u64, std::time::Instant)>> = std::sync::Mutex::new(None);

/// With `DARNER_PLAYER_AUTO=1`: when the player has been Lucia for 20 s and another model is
/// asked for, the change is owed, with no choice made in the menu. Only Lucia: Jason stays.
fn lucia_becomes(base: usize) {
    if std::env::var_os("DARNER_PLAYER_AUTO").is_none_or(|v| v != "1") || DUE.load(Relaxed) || darner_gpu::SETTINGS_MENU_OPEN.load(Relaxed) {
        return;
    }
    let mut seen = SEEN_LUCIA.lock().unwrap_or_else(|e| e.into_inner());
    let player = local_player(base);
    let is_lucia = player != 0 && mem::u64(player as usize + 0x20).and_then(|r| true_key(r as usize)) == Some(KNOWN[4].1);
    let wants_other = wanted().is_some_and(|name| !matches!(asked(&name), Asked::Key(key) if key == KNOWN[4].1));
    if !is_lucia || !wants_other {
        *seen = None;
        return;
    }
    match *seen {
        Some((ped, since)) if ped == player => {
            if since.elapsed() >= std::time::Duration::from_secs(20) {
                say(format_args!("the player has been Lucia for 20 s: the model asked for is made in her place"));
                *seen = None;
                GIVEN_UP.store(false, Relaxed);
                NOTED.store(false, Relaxed);
                DUE.store(true, Relaxed);
            }
        }
        _ => *seen = Some((player, std::time::Instant::now())),
    }
}

// ---- Which of a model's looks the player is built in ----
//
// The make-the-player routine takes the model's default appearance with index 0:
// `0x14267394d  call 0x145b56080(out, model number, r8d = 0)`, and then
// `0x142673958  call 0x145b56120(ecx = model number, edx = 0)`, whose entry, if there is one,
// gives the id the appearance is made from. A model's wardrobe list has one entry per index
// (cs_vicki: 15). `DARNER_PLAYER_LOOK=<n>` (the F1 menu's VICKI LOOK) puts that index in
// both calls while we make the player ourselves, so she is built in her n-th look.
const LOOK_SITE_A: usize = 0x0267_394d;
const LOOK_TARGET_A: usize = 0x05b5_6080;
const LOOK_SITE_B: usize = 0x0267_3958;
const LOOK_TARGET_B: usize = 0x05b5_6120;
/// Set when the look asked for changed: the player is made anew though the model is the same.
static LOOK_CHANGED: AtomicBool = AtomicBool::new(false);
static LOOK_SEEN: AtomicUsize = AtomicUsize::new(0);
/// [`restore`] as it was last looked at (2: not yet).
static RESTORE_SEEN: AtomicUsize = AtomicUsize::new(2);

fn look_asked() -> usize {
    std::env::var("DARNER_PLAYER_LOOK").ok().and_then(|v| v.trim().parse::<usize>().ok()).filter(|n| *n < 64).unwrap_or(0)
}

/// Before `0x145b56080(out, number, index)` in the make-the-player routine.
unsafe extern "C" fn look_a(regs: *mut Regs) {
    // SAFETY: `callhook`'s saved registers.
    let regs = unsafe { &mut *regs };
    if SWITCHING.load(Relaxed) {
        regs.r8 = look_asked() as u64;
    }
}

/// Before `0x145b56120(number, index)` in the make-the-player routine.
unsafe extern "C" fn look_b(regs: *mut Regs) {
    // SAFETY: `callhook`'s saved registers.
    let regs = unsafe { &mut *regs };
    if SWITCHING.load(Relaxed) {
        regs.rdx = look_asked() as u64;
    }
}

/// The call in the title's every-frame removal of peds, and what it calls.
const EVERY_FRAME_SITE: usize = 0x021f_1fe4;
const EVERY_FRAME_TARGET: usize = 0x00c4_ce10;
static TICKS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Before the title's every-frame removal of peds: every 20th time, a look at the menu's choice.
unsafe extern "C" fn tick(_regs: *mut Regs) {
    let n = TICKS.fetch_add(1, Relaxed);
    if n == 0 {
        say(format_args!("the every-frame hook runs"));
    }
    // Every time: the title comes here when it has peds to remove, not every frame (in a quiet
    // place a look every 20th time took minutes, 2026-12-01).
    if SWITCHING.swap(true, Relaxed) {
        return;
    }
    let _ = std::panic::catch_unwind(|| {
        changed_choice();
        lucia_becomes(BASE.load(Relaxed));
        due(BASE.load(Relaxed));
    });
    SWITCHING.store(false, Relaxed);
}

/// Notes a change of the menu's choice since it was last looked at: a change of the player's
/// model is then owed ([`due`]).
fn changed_choice() {
    // The choice is made in the F1 menu: looked at once that is closed, when it is settled.
    if darner_gpu::SETTINGS_MENU_OPEN.load(Relaxed) {
        return;
    }
    // The F1 menu's VICKY MOD (`DARNER_PLAYER_RESTORE`): a change since it was last looked at
    // dresses the player at once, in Lucia's own look or in the other one again. 2: not yet
    // looked at, so what the run started with is no change.
    let restoring = restore() as usize;
    let before = RESTORE_SEEN.swap(restoring, Relaxed);
    if before != 2 && before != restoring {
        say(format_args!("VICKY MOD is now {}", if restoring == 1 { "OFF: she is Lucia" } else { "ON" }));
        wears_restore_changed(BASE.load(Relaxed), restoring == 1);
    }
    let look = look_asked();
    // A change of the look makes the player anew only when the player is the model asked for
    // already: on 2026-12-02 a setting left over from the run before counted as a change at
    // the start and turned Jason into her.
    let is_her = || {
        let base = BASE.load(Relaxed);
        let player = local_player(base);
        let now = mem::u64(player as usize + 0x20).and_then(|r| true_key(r as usize));
        player != 0 && wanted().is_some_and(|name| matches!(asked(&name), Asked::Key(key) if Some(key) == now))
    };
    let look_changed = LOOK_SEEN.swap(look, Relaxed) != look;
    if look_changed {
        say(format_args!("VICKI LOOK is now {look}"));
        wears_look_changed(BASE.load(Relaxed));
        if is_her() {
            LOOK_CHANGED.store(true, Relaxed);
            GIVEN_UP.store(false, Relaxed);
            NOTED.store(false, Relaxed);
            DUE.store(true, Relaxed);
        } else {
            say(format_args!("  the player is not that model now: it applies when she is next made"));
        }
    }
    let now = wanted();
    let mut choice = CHOICE.lock().unwrap_or_else(|e| e.into_inner());
    match &*choice {
        // The first look: what the run started with, which the title's own making of the
        // player has seen or will see.
        None => *choice = Some(now),
        Some(before) if *before == now => {}
        Some(_) => {
            say(format_args!("PLAY AS is now {}", now.as_deref().unwrap_or("the title's own model")));
            *choice = Some(now);
            GIVEN_UP.store(false, Relaxed);
            NOTED.store(false, Relaxed);
            DUE.store(true, Relaxed);
        }
    }
}

/// Makes the change of the player's model that is owed, once it can be made: the menu is
/// closed, there is a player, the model is in the title's map, and the player is on foot.
/// Owed after a change of the menu's choice, and when the model asked for at the start was
/// not yet in the map as the title made the player.
fn due(base: usize) {
    if !DUE.load(Relaxed) || darner_gpu::SETTINGS_MENU_OPEN.load(Relaxed) {
        return;
    }
    if GIVEN_UP.load(Relaxed) {
        DUE.store(false, Relaxed);
        return;
    }
    let player = local_player(base);
    if player == 0 {
        // The title's own making of the player sees the choice.
        return;
    }
    let own = TITLES_KEY.load(Relaxed);
    let wanted = wanted();
    let shown = wanted.as_deref().unwrap_or("the title's own model");
    let waits = |why: &str| {
        if !NOTED.swap(true, Relaxed) {
            say(format_args!("{shown} is not made yet: {why}; looked at again from time to time"));
        }
    };
    // The title's own model must be there too: it is the key the routine is called with, and
    // what is built if the other cannot be.
    let Some(owns) = lookup(base, LAYOUT, own) else {
        say(format_args!("{shown} is not made at once: the title's own key is not known or not in its map; it applies at the next load"));
        DUE.store(false, Relaxed);
        return;
    };
    // The model the player should be built from.
    let target = match wanted.as_deref() {
        // "The game's own": Jason's model if it is there (the key the title makes the player
        // with at a session's start is a stand-in's), else that stand-in.
        None => lookup(base, LAYOUT, KNOWN[2].1).unwrap_or(owns),
        Some(name) => match asked(name) {
            Asked::Key(key) => match lookup(base, LAYOUT, key) {
                Some(model) if fits(model).0 => model,
                Some(_) => {
                    say(format_args!("{shown} is not a ped's model, or the title refuses it: nothing is changed"));
                    DUE.store(false, Relaxed);
                    return;
                }
                None => return waits("it is not in the title's map"),
            },
            // No key known: every record of the map is searched, so this is tried once.
            Asked::Hash(_) => {
                let (found, notes) = find(base, LAYOUT, own, name);
                for note in notes {
                    say(format_args!("  {note}"));
                }
                match found.filter(|model| fits(*model).0) {
                    Some(model) => model,
                    None => {
                        say(format_args!("{shown} was not found as a ped's model: nothing is changed"));
                        DUE.store(false, Relaxed);
                        return;
                    }
                }
            }
        },
    };
    let current = mem::u64(player as usize + 0x20).and_then(|record| true_key(record as usize));
    if current == Some(target.key) && !LOOK_CHANGED.load(Relaxed) {
        // Nothing to change.
        DUE.store(false, Relaxed);
        return;
    }
    if crate::mousehook::vehicle_seat_of(base, player) != crate::mousehook::VehicleSeat::None {
        return waits("the player is in a vehicle");
    }
    DUE.store(false, Relaxed);
    LOOK_CHANGED.store(false, Relaxed);
    switch_now(base, player, own, target, shown);
}

/// The place to hand the make-the-player routine so that the new ped's feet come where the
/// feet of the ped with the stored place `stored` are: the stored place in the world
/// ([`world_place`]), with the float of the OLD ped's model record added to its height. The
/// routine is given the height of the ground and takes the new model's float off it; the old
/// ped's height is the ground's less its own model's float.
fn place_for(stored: &[u8; 16], record_height: f32) -> [f32; 4] {
    let [x, y, z] = world_place(stored);
    let height = if record_height.is_finite() && record_height.abs() < 8.0 { record_height } else { 0.0 };
    [x, y, z + height, 0.0]
}

/// Destroys the player's ped and has the title make it anew where it stood, with the title's
/// own key `own`; the hook at the entry of the make-the-player routine then swaps the key as
/// asked, to `target`'s.
fn switch_now(base: usize, player: u64, own: u64, target: Model, shown: &str) {
    #[repr(align(16))]
    struct Position([u8; 16]);
    let mut stored = [0u8; 16];
    if !mem::bytes(player as usize + PED_POSITION, &mut stored) {
        say(format_args!("{shown} is not made at once (the ped's place cannot be read); it applies at the next load"));
        return;
    }
    // The float of the model the ped that stands there now was built from.
    let height = mem::u64(player as usize + 0x20)
        .and_then(|record| mem::u32(record as usize + RECORD_HEIGHT))
        .map_or(0.0, f32::from_bits);
    let place = place_for(&stored, height);
    let mut position = Position([0; 16]);
    for (lane, value) in place.iter().enumerate() {
        position.0[lane * 4..lane * 4 + 4].copy_from_slice(&value.to_le_bytes());
    }
    let given = own;
    say(format_args!(
        "{shown} (model {}, key {:#018x}): the player's ped at {player:#x} (place in the world {place:?}) is destroyed and made anew",
        target.number, target.key
    ));
    own_key_back();
    if target.key != KNOWN[2].1 && target.key != KNOWN[4].1 {
        like_lucia(base, target.record);
    }
    let object = spawn_object_of(base, player);
    let marks = marks_of(base, player);
    // SAFETY: the title's own routine for this, checked at the start to be this build's,
    // on the thread and at the place where the title removes peds itself.
    let destroy: unsafe extern "C" fn(u64) = unsafe { std::mem::transmute(base + DESTROY_PLAYER) };
    // SAFETY: as above; the ped is the local player's, read just now.
    unsafe { destroy(player) };
    if local_player(base) != 0 {
        say(format_args!("  the title did not let go of the player's ped: nothing more is done"));
        return;
    }
    // SAFETY: the routine we hook, with a position of our own (16-byte aligned, as it reads
    // it) and the title's own key; the hook at its entry swaps the key as asked.
    let create: unsafe extern "C" fn(*mut u8, u64) = unsafe { std::mem::transmute(base + CREATE_PLAYER) };
    // SAFETY: as above.
    unsafe { create(position.0.as_mut_ptr(), target.key) };
    if local_player(base) == 0 && target.key != given {
        say(format_args!("  no player came of it: the title's own model is built instead"));
        // SAFETY: as above, with the key the title itself made the player with.
        unsafe { create(position.0.as_mut_ptr(), given) };
    }
    let made = local_player(base);
    let record = mem::u64(made as usize + 0x20).unwrap_or(0);
    say(format_args!(
        "  the player's ped is now at {made:#x}, its model record at {record:#x} (key {:#018x})",
        mem::u64(record as usize + RECORD_KEY).unwrap_or(0)
    ));
    if let Some(object) = object.filter(|_| made != 0) {
        bind_spawn_object(base, object, made);
    }
    if made != 0 {
        story_marks(base, marks, made);
    }
    if made != 0 && mem::u64(record as usize + RECORD_KEY) == Some(target.key) {
        pass_as_lead(record as usize, target.key);
    }
}

// ---- "Lucia wears": Lucia stays Lucia and is dressed in another model's look ----
//
// `DARNER_LUCIA_WEARS=<model>` (e.g. `cs_vicki`). Seen in the game on 2026-12-02: with Lucia
// built from cs_vicki's model the player still looked like Lucia, because the save's look was
// put on her. So what is seen is the look (an appearance: a look's id and the hash a model's
// outfits are filed under), not the model. Here Lucia's model, record, animations and state
// are left as the title has them, and wherever a ped of Lucia's model is dressed
// (`0x140dc3fb0` builds it dressed, `0x142778520` dresses one that exists) the appearance
// handed over is replaced by the other model's default one.
const APPLY_OUTFIT: usize = 0x0277_8520;
const APPLY_OUTFIT_PROLOGUE: [u8; 19] = [0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xEC, 0x08, 0x01, 0x00, 0x00];
const BUILD_PED: usize = 0x00dc_3fb0;
const BUILD_PED_PROLOGUE: [u8; 14] = [0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x60];
const DEFAULT_LOOK: usize = 0x05b5_6080;
/// Where a model record keeps the hash its outfits are filed under.
const RECORD_WARDROBE: usize = 0x21c;
static WEARS_KEY: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static WEARS_LOOK: AtomicUsize = AtomicUsize::new(0);
static WEARS_FILED: AtomicUsize = AtomicUsize::new(0);
static WEARS_LUCIA_RECORD: AtomicUsize = AtomicUsize::new(0);
static WEARS_LUCIA_NUMBER: AtomicUsize = AtomicUsize::new(NO_MODEL as usize);
/// Lucia's own default appearance (16 bytes of ours), for [`restore`].
static WEARS_OWN_LOOK: AtomicUsize = AtomicUsize::new(0);
static WEARS_READY: AtomicBool = AtomicBool::new(false);
static WEARS_BUSY: AtomicBool = AtomicBool::new(false);
static WEARS_SAID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Takes the other model's default appearance, once both models are in the title's map, and
/// has the title load that look's files for Lucia's model the way its make-the-player routine
/// loads a look (`0x145bafa20(out, number, appearance*, 1)`, which waits for them).
fn wears_ready(base: usize) -> bool {
    if WEARS_READY.load(Relaxed) {
        return true;
    }
    if WEARS_BUSY.swap(true, Relaxed) {
        return false;
    }
    let ready = (|| {
        let other = lookup(base, LAYOUT, WEARS_KEY.load(Relaxed))?;
        let lucia = lookup(base, LAYOUT, KNOWN[4].1)?;
        let filed = mem::u32(other.record + RECORD_WARDROBE)?;
        let look: &'static mut [u8; 16] = Box::leak(Box::new([0u8; 16]));
        // SAFETY: the title's routine that fills a model's default appearance, as its
        // make-the-player routine calls it, with 16 bytes of ours for its 12.
        let default: unsafe extern "C" fn(*mut u8, u32, u32) = unsafe { std::mem::transmute(base + DEFAULT_LOOK) };
        // SAFETY: as above.
        unsafe { default(look.as_mut_ptr(), other.number, look_asked() as u32) };
        if u32::from_le_bytes([look[4], look[5], look[6], look[7]]) != filed {
            say(format_args!("Lucia wears: the other model's appearance {:02x?} is not filed under its own {filed:#010x}: off", &look[..12]));
            WEARS_KEY.store(0, Relaxed);
            return None;
        }
        let own: &'static mut [u8; 16] = Box::leak(Box::new([0u8; 16]));
        // SAFETY: as above, for Lucia's own model and its default look.
        unsafe { default(own.as_mut_ptr(), lucia.number, 0) };
        WEARS_OWN_LOOK.store(own.as_ptr() as usize, Relaxed);
        if restore() {
            say(format_args!("Lucia wears: RESTORE is on: nothing is dressed in the other look; Lucia's own default look is {:02x?}", &own[..12]));
        }
        let out: &'static mut [u8; 0x40] = Box::leak(Box::new([0u8; 0x40]));
        // SAFETY: the title's loader with the arguments its make-the-player routine gives it.
        let load: unsafe extern "C" fn(*mut u8, u32, *const u8, u8) = unsafe { std::mem::transmute(base + 0x05ba_fa20) };
        // SAFETY: as above, on the title's own thread.
        unsafe { load(out.as_mut_ptr(), lucia.number, look.as_ptr(), 1) };
        WEARS_LOOK.store(look.as_ptr() as usize, Relaxed);
        WEARS_FILED.store(filed as usize, Relaxed);
        WEARS_LUCIA_RECORD.store(lucia.record, Relaxed);
        WEARS_LUCIA_NUMBER.store(lucia.number as usize, Relaxed);
        say(format_args!(
            "Lucia wears: peds of Lucia's model {} (record {:#x}) are dressed in {:02x?} (model {}, look {}); its files were asked for",
            lucia.number,
            lucia.record,
            &look[..12],
            other.number,
            look_asked()
        ));
        Some(())
    })()
    .is_some();
    WEARS_READY.store(ready, Relaxed);
    WEARS_BUSY.store(false, Relaxed);
    ready
}

/// After a change of the F1 menu's VICKI LOOK in "Lucia wears": the other model's look of that
/// number is taken into the same 16 bytes and its files are asked for, so that the next time
/// the title dresses a ped of Lucia's model it is that look. If the player is a ped of Lucia's
/// model, the title is asked to dress it at once (see below).
fn wears_look_changed(base: usize) {
    let look = WEARS_LOOK.load(Relaxed);
    if WEARS_KEY.load(Relaxed) == 0 || look == 0 || !WEARS_READY.load(Relaxed) || restore() {
        return;
    }
    let (Some(other), Some(lucia)) = (lookup(base, LAYOUT, WEARS_KEY.load(Relaxed)), lookup(base, LAYOUT, KNOWN[4].1)) else {
        return;
    };
    log_looks(base);
    let mut new = [0u8; 16];
    // SAFETY: as in `wears_ready`.
    let default: unsafe extern "C" fn(*mut u8, u32, u32) = unsafe { std::mem::transmute(base + DEFAULT_LOOK) };
    // SAFETY: as above.
    unsafe { default(new.as_mut_ptr(), other.number, look_asked() as u32) };
    let stock_filed = mem::u32(other.record + RECORD_WARDROBE).unwrap_or(0);
    if u32::from_le_bytes([new[4], new[5], new[6], new[7]]) != stock_filed {
        say(format_args!("Lucia wears: the other model has no look {}: the look stays as it is", look_asked()));
        return;
    }
    WEARS_FILED.store(stock_filed as usize, Relaxed);
    // SAFETY: the 16 bytes `wears_ready` leaked for this, written on the title's own thread.
    unsafe { std::ptr::copy_nonoverlapping(new.as_ptr(), look as *mut u8, 12) };
    let out: &'static mut [u8; 0x40] = Box::leak(Box::new([0u8; 0x40]));
    // SAFETY: the title's loader with the arguments its make-the-player routine gives it.
    let load: unsafe extern "C" fn(*mut u8, u32, *const u8, u8) = unsafe { std::mem::transmute(base + 0x05ba_fa20) };
    // SAFETY: as above.
    unsafe { load(out.as_mut_ptr(), lucia.number, look as *const u8, 1) };
    say(format_args!("Lucia wears: the look is now {:02x?} (look {})", &new[..12], look_asked()));
    // At once, if the player is a ped of Lucia's model: the title's own routine for dressing a
    // ped that exists is asked to put the look on. Read on 2026-12-02: `0x1419e4e60(ped,
    // appearance*, op, token, block*, block*)` hands on to `0x142778520`; op 2 is what the
    // wardrobe's own caller passes (`0x1427782f0`); the token must equal the qword at `+0x3d8`
    // of the look's outfit record (`0x1427785ca`); the two 32-byte blocks are callbacks, and
    // with the qword at `+8` of both zero the title registers none (`0x141b88100`).
    let player = local_player(base);
    if player == 0 || mem::u64(player as usize + 0x20) != Some(WEARS_LUCIA_RECORD.load(Relaxed) as u64) {
        say(format_args!("  the player is not a ped of Lucia's model now: it shows when the title next dresses her"));
        return;
    }
    // SAFETY: two of the title's routines with the arguments its own code gives them.
    let (record_of, dress): (unsafe extern "C" fn(*const u8) -> u64, unsafe extern "C" fn(u64, *const u8, u8, u64, *const u8, *const u8) -> u8) =
        unsafe { (std::mem::transmute(base + 0x0277_8940), std::mem::transmute(base + 0x019e_4e60)) };
    // SAFETY: as above, on the title's own thread.
    let record = unsafe { record_of(look as *const u8) } as usize;
    let Some(token) = mem::u64(record + 0x3d8).filter(|_| record >= 0x1_0000) else {
        say(format_args!("  the look's outfit record was not found: it shows when the title next dresses her"));
        return;
    };
    let blocks = [[0u8; 32]; 2];
    // SAFETY: as above; the blocks are ours and empty.
    let done = unsafe { dress(player, look as *const u8, 2, token, blocks[0].as_ptr(), blocks[1].as_ptr()) };
    say(format_args!("  the title was asked to dress the player's ped at {player:#x} in it (record {record:#x}, token {token:#x}): {}", if done != 0 { "taken" } else { "refused" }));
}

/// After a change of the F1 menu's VICKY MOD (see [`restore`]). Turned off, the title is asked
/// to dress the player in Lucia's own default look at once, the way a change of VICKI LOOK
/// asks for the other one; the looks the title then puts together are built on that, and what
/// it next saves is hers. Turned on again, it is a change of VICKI LOOK to the look chosen.
fn wears_restore_changed(base: usize, restoring: bool) {
    if WEARS_KEY.load(Relaxed) == 0 || !WEARS_READY.load(Relaxed) {
        return;
    }
    if !restoring {
        wears_look_changed(base);
        return;
    }
    let own = WEARS_OWN_LOOK.load(Relaxed);
    if own == 0 {
        return;
    }
    let out: &'static mut [u8; 0x40] = Box::leak(Box::new([0u8; 0x40]));
    // SAFETY: the title's loader with the arguments its make-the-player routine gives it.
    let load: unsafe extern "C" fn(*mut u8, u32, *const u8, u8) = unsafe { std::mem::transmute(base + 0x05ba_fa20) };
    // SAFETY: as above, on the title's own thread.
    unsafe { load(out.as_mut_ptr(), WEARS_LUCIA_NUMBER.load(Relaxed) as u32, own as *const u8, 1) };
    let player = local_player(base);
    if player == 0 || mem::u64(player as usize + 0x20) != Some(WEARS_LUCIA_RECORD.load(Relaxed) as u64) {
        say(format_args!("  the player is not a ped of Lucia's model now: it shows when the title next dresses her"));
        return;
    }
    // SAFETY: two of the title's routines with the arguments its own code gives them (see
    // `wears_look_changed`).
    let (record_of, dress): (unsafe extern "C" fn(*const u8) -> u64, unsafe extern "C" fn(u64, *const u8, u8, u64, *const u8, *const u8) -> u8) =
        unsafe { (std::mem::transmute(base + 0x0277_8940), std::mem::transmute(base + 0x019e_4e60)) };
    // SAFETY: as above, on the title's own thread.
    let record = unsafe { record_of(own as *const u8) } as usize;
    let Some(token) = mem::u64(record + 0x3d8).filter(|_| record >= 0x1_0000) else {
        say(format_args!("  the outfit record of Lucia's own look was not found: it shows when the title next dresses her"));
        return;
    };
    let blocks = [[0u8; 32]; 2];
    // SAFETY: as above; the blocks are ours and empty.
    let done = unsafe { dress(player, own as *const u8, 2, token, blocks[0].as_ptr(), blocks[1].as_ptr()) };
    say(format_args!("  the title was asked to dress the player's ped at {player:#x} in Lucia's own default look (record {record:#x}, token {token:#x}): {}", if done != 0 { "taken" } else { "refused" }));
}

/// Cleared when the title makes the player (a session starts): the look's files are then
/// asked for again before the look is next handed over. Seen on 2026-12-02: after "new game"
/// (a new session) Lucia was dressed in the other look and was invisible; the files had been
/// asked for once, in the session before.
static WEARS_LOADED: AtomicBool = AtomicBool::new(true);

/// Has the title load the other look's files for Lucia's model if this session has not yet.
fn wears_loaded(base: usize) {
    if WEARS_LOADED.swap(true, Relaxed) {
        return;
    }
    let (look, number) = (if restore() { WEARS_OWN_LOOK.load(Relaxed) } else { WEARS_LOOK.load(Relaxed) }, WEARS_LUCIA_NUMBER.load(Relaxed) as u32);
    if look == 0 {
        return;
    }
    let out: &'static mut [u8; 0x40] = Box::leak(Box::new([0u8; 0x40]));
    // SAFETY: the title's loader with the arguments its make-the-player routine gives it.
    let load: unsafe extern "C" fn(*mut u8, u32, *const u8, u8) = unsafe { std::mem::transmute(base + 0x05ba_fa20) };
    // SAFETY: as above, on the title's own thread.
    unsafe { load(out.as_mut_ptr(), number, look as *const u8, 1) };
    say(format_args!("Lucia wears: a new session: the look's files were asked for again"));
}

/// For a map of the other model's looks: of every look whose outfit record the title has made
/// (`0x142778940(appearance*)`; a record is made when a look is first used), what it is made
/// of. Seen in the records on 2026-12-02: `+0x190` leads to its components (count at `+0x198`;
/// 24 bytes each: component, variant, variant, slot, look, 1), `+0x2d8` to what is drawn
/// (count at `+0x2e0`; 16 bytes each: two hashes, first material u16, material count u16, four
/// bytes). The byte at `+0x3b` is the record's stage (5: ready). Hashes only; written at every
/// change of VICKI LOOK, so that after stepping through all of them the last entry has them all.
fn log_looks(base: usize) {
    let Some(other) = lookup(base, LAYOUT, WEARS_KEY.load(Relaxed)) else {
        return;
    };
    // SAFETY: two of the title's routines with the arguments its own code gives them.
    let (default, record_of): (unsafe extern "C" fn(*mut u8, u32, u32), unsafe extern "C" fn(*const u8) -> u64) =
        unsafe { (std::mem::transmute(base + DEFAULT_LOOK), std::mem::transmute(base + 0x0277_8940)) };
    for look in 0..16u32 {
        let mut appearance = [0u8; 16];
        // SAFETY: as above, on the title's own thread.
        let record = unsafe {
            default(appearance.as_mut_ptr(), other.number, look);
            record_of(appearance.as_ptr())
        } as usize;
        if record < 0x1_0000 {
            continue;
        }
        let list = |at: usize, size: usize, show: &dyn Fn(usize) -> String| -> String {
            let (Some(first), Some(count)) = (mem::u64(record + at).filter(|p| *p >= 0x1_0000), mem::u32(record + at + 8).filter(|n| *n <= 64)) else {
                return "?".into();
            };
            (0..count as usize).map(|i| show(first as usize + i * size)).collect::<Vec<_>>().join(" ")
        };
        let components = list(0x190, 24, &|e| format!("{:08x}/{:08x}", mem::u32(e).unwrap_or(0), mem::u32(e + 12).unwrap_or(0)));
        let drawn = list(0x2d8, 16, &|e| format!("{:08x}x{}", mem::u32(e).unwrap_or(0), mem::u16(e + 10).unwrap_or(0)));
        say(format_args!(
            "  map: look {look} (id {:08x}, stage {}): components/slots {components}; drawn parts x materials {drawn}",
            u32::from_le_bytes([appearance[0], appearance[1], appearance[2], appearance[3]]),
            mem::u8(record + 0x3b).unwrap_or(0)
        ));
    }
}

/// The other model's appearance in place of `appearance`, unless that is it already or is
/// not an ordinary one.
fn worn(appearance: u64) -> Option<u64> {
    if appearance < 0x1_0000 {
        return None;
    }
    // Of any kind (the low four bits of the byte at +8): on 2026-12-02 only "ordinary" ones
    // (kind 4) were replaced; Lucia was built in the other look and then looked like Lucia
    // again, so the save's outfit, which the player can change, is of another kind.
    let filed = mem::u32(appearance as usize + 4)?;
    // RESTORE (see [`restore`]): only a look the title put together itself that holds none
    // of Lucia's own body is replaced, and by Lucia's own default look. A look that cannot
    // be read is left as it is.
    if restore() {
        let composed = mem::u8(appearance as usize + 8).is_some_and(|k| k & 0xf == 3);
        let own = WEARS_OWN_LOOK.load(Relaxed) as u64;
        return (composed && own != 0 && lucias_body(appearance) == Some(false)).then_some(own);
    }
    // VICKI WARDROBE on: a look the title put together itself (kind 3: a save's outfit, the
    // wardrobe's, a barber's, a shop's) is left to it. The title builds such a look on what
    // she wears, the other model's look, so she stays the other model in Lucia's clothes
    // (seen by the owner on 2026-12-03). Off, the default, it is replaced like every other.
    // Known with it on: a story scene can lay Lucia's hair or skin pieces over her, and a
    // scene that builds its look from nothing shows Lucia whole.
    //
    // AUTO does the same, except for a composed look that holds one of Lucia's own body
    // parts: such a look was put together from nothing for Lucia herself (the prison scene,
    // 2026-12-03), and is replaced by the other model's look as with the switch off. Nothing
    // is put together by us for it and no files are asked for.
    if mem::u8(appearance as usize + 8).is_some_and(|k| k & 0xf == 3) {
        match wardrobe() {
            Wardrobe::On => return None,
            Wardrobe::Auto if !lucias_body_in(appearance) => return None,
            _ => {}
        }
    }
    (filed as usize != WEARS_FILED.load(Relaxed)).then(|| WEARS_LOOK.load(Relaxed) as u64)
}

#[derive(Clone, Copy, PartialEq)]
enum Wardrobe {
    Off,
    On,
    Auto,
}

/// `DARNER_PLAYER_WARDROBE` (the F1 menu's VICKI WARDROBE, read at each use so that the
/// menu's change holds at once): `1` lets the title's own composed looks through, `auto`
/// all of them but those with Lucia's own body.
fn wardrobe() -> Wardrobe {
    match std::env::var("DARNER_PLAYER_WARDROBE").as_deref().map(str::trim) {
        Ok("1") => Wardrobe::On,
        Ok("auto") => Wardrobe::Auto,
        _ => Wardrobe::Off,
    }
}

/// `DARNER_PLAYER_RESTORE=1` (a start file's switch, read at each use): the way back to the
/// title's own Lucia for a save made while she wore the other look. Seen on 2026-12-04, by
/// two players and then here: such a save, loaded without the mod, shows Lucia's clothes,
/// hair and teeth and no head, eyes or body. The title keeps the player's outfit as the
/// pieces she wears, the other model's body among them, and without the mod those are not
/// to be had for Lucia's model. With this switch nothing is dressed in the other look; a
/// look the title put together that holds none of Lucia's own body is replaced by Lucia's
/// own default look, so that what the title next saves is hers again.
fn restore() -> bool {
    std::env::var("DARNER_PLAYER_RESTORE").is_ok_and(|v| v.trim() == "1")
}

/// Lucia's own body parts: the components of kind "bodypart" in her wardrobe that the other
/// model's wardrobe (cs_vicki) does not have, from our catalogue of both (2026-12-02). Her
/// default outfit holds eight of them.
#[rustfmt::skip]
const LUCIA_BODY: [u32; 28] = [
    0x0156_dbab, 0x06be_d6f8, 0x07d2_7af3, 0x144e_6ee3, 0x1c2a_333b, 0x1da9_07af, 0x202c_c73f, 0x343c_3d48,
    0x4086_335a, 0x492e_ee75, 0x4940_0ca6, 0x5ba5_864b, 0x5ca5_6403, 0x5f68_91a8, 0x6675_a3a8, 0x998d_7603,
    0x9b09_8d4e, 0xa4ee_28a8, 0xabc6_37da, 0xb669_3d58, 0xc4a5_0ff5, 0xc692_bc3f, 0xcd0b_9b15, 0xdc18_0dce,
    0xdd50_0b66, 0xdde9_3772, 0xf058_5a87, 0xf4bb_0664,
];

/// What AUTO found for the composed looks of this session: id, filed hash, whether one of
/// Lucia's own body parts is in it. Emptied when a session starts.
static AUTO_SEEN: std::sync::Mutex<Vec<(u32, u32, Option<bool>)>> = std::sync::Mutex::new(Vec::new());

/// [`lucias_body`], with a look that cannot be read counted as not Lucia's.
fn lucias_body_in(asked: u64) -> bool {
    lucias_body(asked).unwrap_or(false)
}

/// Whether the composed look at `asked` holds one of Lucia's own body parts. The look is
/// opened into its pieces with the title's own composer: a state of our own
/// (`0x141ad8d40`), emptied (`0x1427750b0`), the look added (`0x142775560`), its entry read
/// (`0x142772490`: the count at `+0x4c`, the {component, variant} pairs behind `+0x50`), the
/// state emptied and given back (`0x141ad8a70`), all under the title's lock for it
/// (`0x147895ab8`). `None`: the look could not be read.
fn lucias_body(asked: u64) -> Option<bool> {
    let base = BASE.load(Relaxed);
    let (Some(id), Some(filed)) = (mem::u32(asked as usize), mem::u32(asked as usize + 4)) else {
        return None;
    };
    if let Ok(seen) = AUTO_SEEN.lock() {
        if let Some(&(_, _, hers)) = seen.iter().find(|s| s.0 == id && s.1 == filed) {
            return hers;
        }
    }
    type Alloc = unsafe extern "C" fn(*mut u32, *mut u8, u8);
    type OnState = unsafe extern "C" fn(u32);
    type AddLook = unsafe extern "C" fn(u32, *const u8, u8, u32) -> u8;
    type Get = unsafe extern "C" fn(u32) -> u64;
    type Lock = unsafe extern "C" fn(usize);
    // SAFETY: the title's routines named above, with the arguments read for them.
    let (alloc, release, clear, add_look, get, lock, unlock): (Alloc, OnState, OnState, AddLook, Get, Lock, Lock) = unsafe {
        (
            std::mem::transmute(base + 0x01ad_8d40),
            std::mem::transmute(base + 0x01ad_8a70),
            std::mem::transmute(base + 0x0277_50b0),
            std::mem::transmute(base + 0x0277_5560),
            std::mem::transmute(base + 0x0277_2490),
            std::mem::transmute(base + 0x0000_4b40),
            std::mem::transmute(base + 0x04d9_dab0),
        )
    };
    let the_lock = base + 0x0789_5ab8;
    let (mut state, mut reused) = (0u32, 0u8);
    let mut pieces: Option<Vec<u32>> = None;
    // SAFETY: on the title's own thread, at a request to dress Lucia; the lock is taken and
    // left as the title's composing routine does, and the state is ours until given back.
    unsafe {
        lock(the_lock);
        alloc(&mut state, &mut reused, 1);
        if state != 0 && state != u32::MAX {
            clear(state);
            add_look(state, asked as *const u8, 0, 0);
            let entry = get(state) as usize;
            if entry >= 0x1_0000 {
                if let (Some(count), Some(pairs)) = (mem::u32(entry + 0x4c).filter(|n| *n <= 128), mem::u64(entry + 0x50)) {
                    pieces = (0..count as usize).map(|i| mem::u32(pairs as usize + i * 8)).collect();
                }
            }
            clear(state);
            release(state);
        }
        unlock(the_lock);
    }
    let hers = pieces.as_ref().map(|p| p.iter().any(|c| LUCIA_BODY.contains(c)));
    let restoring = restore();
    say(format_args!(
        "VICKI WARDROBE {}: composed look id {id:#010x} filed {filed:#010x}: {}",
        if restoring { "restore" } else { "auto" },
        match (&pieces, hers) {
            (Some(p), Some(true)) if restoring => format!("{} pieces, Lucia's own body among them: let through", p.len()),
            (Some(p), Some(true)) => format!("{} pieces, Lucia's own body among them: the other look is put on in its place", p.len()),
            (Some(p), _) if restoring => format!("{} pieces, none of Lucia's own body: Lucia's own default look is put on in its place", p.len()),
            (Some(p), _) => format!("{} pieces, none of Lucia's own body: let through", p.len()),
            (None, _) => "could not be read: let through".to_owned(),
        }
    ));
    if let Ok(mut seen) = AUTO_SEEN.lock() {
        if seen.len() < 4096 {
            seen.push((id, filed, hers));
        }
    }
    hers
}

/// Every request to dress or build Lucia is written with the time since the run began, the
/// ped and the title code that asked, so that a run of them (seen 2026-12-02: the same look
/// asked for hundreds of times, the ped rebuilt each time) can be laid beside what was seen.
/// At most 20,000 lines a run.
fn wears_said(what: &str, appearance: u64, ped: u64, asker: u64) {
    static BEGAN: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    static LAST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = WEARS_SAID.fetch_add(1, Relaxed);
    if n >= 20_000 {
        return;
    }
    let now = BEGAN.get_or_init(std::time::Instant::now).elapsed().as_millis() as u64;
    let since = now.saturating_sub(LAST.swap(now, Relaxed));
    say(format_args!(
        "Lucia wears: +{:02}:{:02}.{} ({since} ms after the last){} {what} (the look handed over was id {:#010x} filed under {:#010x}, kind and flags {:#010x}; ped {ped:#x}; asked from title+{:#x}; time {})",
        now / 60_000,
        now / 1000 % 60,
        now / 100 % 10,
        if n > 0 && since < 3000 { " REPEAT" } else { "" },
        mem::u32(appearance as usize).unwrap_or(0),
        mem::u32(appearance as usize + 4).unwrap_or(0),
        mem::u32(appearance as usize + 8).unwrap_or(0),
        asker.wrapping_sub(BASE.load(Relaxed) as u64),
        n + 1
    ));
}

/// At the entry of the routine that dresses a ped that exists: `rcx` the ped, `rdx` the appearance.
unsafe extern "C" fn wears_outfit_entered(regs: *mut Regs) {
    // SAFETY: `callhook`'s saved registers.
    let regs = unsafe { &mut *regs };
    if WEARS_KEY.load(Relaxed) == 0 || regs.rcx < 0x1_0000 || !wears_ready(BASE.load(Relaxed)) {
        return;
    }
    if mem::u64(regs.rcx as usize + 0x20) != Some(WEARS_LUCIA_RECORD.load(Relaxed) as u64) {
        return;
    }
    if worn(regs.rdx).is_none() {
        wears_said("a ped of Lucia's model was dressed in a look that is the other model's already, or unreadable: left", regs.rdx, regs.rcx, regs.ret);
    }
    if let Some(look) = worn(regs.rdx) {
        wears_loaded(BASE.load(Relaxed));
        wears_said(if restore() { "a ped of Lucia's model was to be dressed: Lucia's own default look is put on" } else { "a ped of Lucia's model was to be dressed: the other look is put on" }, regs.rdx, regs.rcx, regs.ret);
        regs.rdx = look;
    }
}

/// The call of the dress routine in the title's wrapper `0x1419e4e60`.
const WRAPPER_DRESS_SITE: usize = 0x019e_4ec8;
/// The last request by that call that was replaced (the ped, the look's 12 bytes, `r8b`,
/// `r9d`), and when it or its last repeat came.
static WEARS_LAST: std::sync::Mutex<Option<((u64, [u8; 12], u8, u32), std::time::Instant)>> = std::sync::Mutex::new(None);
static WEARS_SKIPPED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// A repeat is left out only while the requests come in a run: this close together.
const WEARS_RUN: std::time::Duration = std::time::Duration::from_millis(1000);

/// Before that call: leaves the call out when it repeats the last replaced request for the
/// same ped within [`WEARS_RUN`] of it. Seen 2026-12-02: after a grenade the title asked for
/// look id 0xb991af9e (filed under 0x44e21c90, kind 1) on Lucia some 14 times a second
/// without end; each was answered with the other look, the ped rebuilt each time (it
/// flickered to its distant version). She wears the other look already, so the repeat is
/// answered "done" (`al` = 1, which the wrapper reads as success).
///
/// Only in a run, since 2026-12-04: a player's log showed one request replaced six seconds
/// into a session, its repeat left out, and nothing more for nine minutes; then "new game"
/// from the pause menu never loaded. Without a limit, the same request minutes later, which
/// is one the title means and waits for, was answered "done" too and never made (and only
/// the first and every thousandth were written, so the log did not show it).
unsafe extern "C" fn wears_dress_called(regs: *mut Regs) {
    // SAFETY: `callhook`'s saved registers.
    let regs = unsafe { &mut *regs };
    regs.rax = 0;
    if WEARS_KEY.load(Relaxed) == 0 || regs.rcx < 0x1_0000 || !wears_ready(BASE.load(Relaxed)) {
        return;
    }
    if mem::u64(regs.rcx as usize + 0x20) != Some(WEARS_LUCIA_RECORD.load(Relaxed) as u64) || worn(regs.rdx).is_none() {
        return;
    }
    let mut look = [0u8; 12];
    if !mem::bytes(regs.rdx as usize, &mut look) {
        return;
    }
    let asked = (regs.rcx, look, regs.r8 as u8, regs.r9 as u32);
    let now = std::time::Instant::now();
    let Ok(mut last) = WEARS_LAST.lock() else {
        return;
    };
    let id = u32::from_le_bytes([look[0], look[1], look[2], look[3]]);
    match last.as_ref() {
        Some((before, at)) if *before == asked && now.duration_since(*at) < WEARS_RUN => {
            regs.rax = 1;
            let n = WEARS_SKIPPED.fetch_add(1, Relaxed) + 1;
            if n == 1 || n.is_multiple_of(1000) {
                say(format_args!("Lucia wears: a repeat of the last request for the same ped was left out (look id {id:#010x}; {n} left out so far)"));
            }
        }
        Some((before, at)) if *before == asked => {
            say(format_args!("Lucia wears: the last request for the same ped again after {} ms: made, not left out (look id {id:#010x})", now.duration_since(*at).as_millis()));
        }
        _ => {}
    }
    // The time of a repeat counts too, so that a run that goes on stays a run.
    *last = Some((asked, now));
}

/// At the entry of the routine that builds a ped dressed: `ecx` the model number, `rdx` the appearance.
unsafe extern "C" fn wears_build_entered(regs: *mut Regs) {
    // SAFETY: `callhook`'s saved registers.
    let regs = unsafe { &mut *regs };
    if WEARS_KEY.load(Relaxed) == 0 || !wears_ready(BASE.load(Relaxed)) {
        return;
    }
    if (regs.rcx as u32 & NO_MODEL) as usize != WEARS_LUCIA_NUMBER.load(Relaxed) {
        return;
    }
    if let Some(look) = worn(regs.rdx) {
        wears_loaded(BASE.load(Relaxed));
        wears_said(if restore() { "a ped of Lucia's model was to be built: it is built in Lucia's own default look" } else { "a ped of Lucia's model was to be built: it is built in the other look" }, regs.rdx, 0, regs.ret);
        regs.rdx = look;
    }
}

/// Places the two hooks of "Lucia wears" when `DARNER_LUCIA_WEARS` names a model. True if on.
///
/// # Safety
/// `base` is the mapped title image and no title thread runs yet.
unsafe fn install_lucia_wears(base: usize) -> bool {
    let Some(name) = std::env::var("DARNER_LUCIA_WEARS").ok().map(|v| v.trim().to_ascii_lowercase()).filter(|v| !v.is_empty() && v != "off" && v != "0") else {
        return false;
    };
    let Asked::Key(key) = asked(&name) else {
        say(format_args!("Lucia wears: {name} has no known key: off"));
        return false;
    };
    if key == KNOWN[4].1 {
        return false;
    }
    WEARS_KEY.store(key, Relaxed);
    // SAFETY: the caller's promise; `hook_entry` checks each prologue first.
    let placed = unsafe {
        callhook::hook_entry(base + APPLY_OUTFIT, &APPLY_OUTFIT_PROLOGUE, wears_outfit_entered)
            .and_then(|()| callhook::hook_entry(base + BUILD_PED, &BUILD_PED_PROLOGUE, wears_build_entered))
    };
    // SAFETY: the caller's promise; the call is checked to be there first.
    if placed.is_ok() && let Err(error) = unsafe { callhook::redirect_call_or_skip(base + WRAPPER_DRESS_SITE, base + APPLY_OUTFIT, wears_dress_called) } {
        say(format_args!("Lucia wears: repeated requests are not left out: {error}"));
    }
    match placed {
        Ok(()) => say(format_args!("Lucia wears: peds of Lucia's model are to be dressed as {name} (hooks at {:#x}, {:#x})", PREFERRED + APPLY_OUTFIT, PREFERRED + BUILD_PED)),
        Err(error) => {
            WEARS_KEY.store(0, Relaxed);
            say(format_args!("Lucia wears: a hook was not placed, so it is off: {error}"));
        }
    }
    true
}

/// Places the hooks when a player model is asked for (see the module).
///
/// # Safety
/// `base` is the mapped title image and no title thread runs yet.
pub unsafe fn install(base: usize) {
    if !asked_for() {
        return;
    }
    let stub = match callhook::after_stub(create_returned) {
        Ok(stub) => stub,
        Err(error) => {
            say(format_args!("hook not placed: {error}"));
            return;
        }
    };
    AFTER.store(stub, Relaxed);
    BASE.store(base, Relaxed);
    // SAFETY: the caller's promise; `hook_entry` checks the prologue first.
    match unsafe { callhook::hook_entry(base + CREATE_PLAYER, &CREATE_PLAYER_PROLOGUE, create_entered) } {
        Ok(()) => say(format_args!(
            "hook placed at {:#x}; asked for at the start: {}",
            PREFERRED + CREATE_PLAYER,
            wanted().as_deref().unwrap_or("nothing (the F1 menu's PLAY AS can name a model)")
        )),
        Err(error) => {
            say(format_args!("hook not placed (another build?): {error}"));
            return;
        }
    }
    // What the run starts with is what the title's own making of the player sees: only a later
    // change of the menu's choice is a change.
    *CHOICE.lock().unwrap_or_else(|e| e.into_inner()) = Some(wanted());
    // SAFETY: the caller's promise.
    let _ = unsafe { install_lucia_wears(base) };
    // The change during play (the swap, see the module) is on unless it is turned off.
    if std::env::var_os("DARNER_PLAYER_SWITCH").is_some_and(|v| v == "0") {
        say(format_args!("a change of PLAY AS during play is off (DARNER_PLAYER_SWITCH=0)"));
        return;
    }
    // SAFETY: the mapped image; ten bytes of its code.
    let found = unsafe { std::slice::from_raw_parts((base + DESTROY_PLAYER) as *const u8, DESTROY_PLAYER_BYTES.len()) };
    if found != DESTROY_PLAYER_BYTES {
        say(format_args!("a change of PLAY AS waits for the next load: the destroy routine is not where this build has it ({found:02x?})"));
        return;
    }
    // The title's every-frame removal of peds (`0x1421f1fe0`: `sub rsp, 0x28; call 0x140c4ce10`):
    // where it destroys peds itself each frame, so where ours is destroyed and made.
    // SAFETY: the caller's promise; `redirect_call` checks that the call is there first.
    let placed = unsafe { callhook::redirect_call(base + EVERY_FRAME_SITE, base + EVERY_FRAME_TARGET, tick) };
    LOOK_SEEN.store(look_asked(), Relaxed);
    // SAFETY: the caller's promise; `redirect_call` checks that each call is there first.
    let looks = unsafe {
        callhook::redirect_call(base + LOOK_SITE_A, base + LOOK_TARGET_A, look_a).and_then(|()| callhook::redirect_call(base + LOOK_SITE_B, base + LOOK_TARGET_B, look_b))
    };
    if let Err(error) = looks {
        say(format_args!("VICKI LOOK is not there: {error}"));
    }
    match placed {
        Ok(()) => say(format_args!("a change of PLAY AS during play is acted on at once (hook at {:#x}; DARNER_PLAYER_SWITCH=0: not)", PREFERRED + EVERY_FRAME_SITE)),
        Err(error) => say(format_args!("a change of PLAY AS waits for the next load: {error}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A stand-in for the title's memory, of our own making: two buckets, three models with
    /// their records (name hash at 0x18, key at 0x60, loaded bit at 0x84, type at 0x99), one
    /// number not in use.
    struct World {
        _memory: Vec<Vec<u64>>,
        base: usize,
        layout: Layout,
    }

    fn put(block: &mut [u64], at: usize, bytes: &[u8]) {
        // SAFETY: inside the block; a test's own memory.
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), block.as_mut_ptr().cast::<u8>().add(at), bytes.len()) };
    }

    const JASON: u64 = 0xfbf1_dae4_1545_b75d;
    const VICKI: u64 = 0x6307_3d1e_e4a0_783a;
    const CAR: u64 = 0x9999_aaaa_bbbb_cccc;

    fn world() -> World {
        let record = |name: u32, key: u64, of_type: u8, loaded: bool| {
            let mut r = vec![0u64; 0x400 / 8];
            put(&mut r, 0x18, &name.to_le_bytes());
            put(&mut r, RECORD_KEY, &key.to_le_bytes());
            put(&mut r, RECORD_LOADED, &[if loaded { 0x40 | LOADED } else { 0x40 }]);
            // The type in the low three bits, with other bits of the byte set.
            put(&mut r, RECORD_TYPE, &[0x18 | of_type]);
            r
        };
        // The lead's files are in memory; Vicki's are not yet, as at the start of a session.
        let jason = record(LEADS_MODEL_NAMES[0], JASON, TYPE_PED, true);
        let vicki = record(name_hash("cs_vicki"), VICKI, TYPE_PED, false);
        let car = record(name_hash("kamacho"), CAR, 5, true);
        // Records' pointers by number, 8 bytes apart; numbers 1, 2 and 5 in use.
        let mut records = vec![0u64; 8];
        records[1] = jason.as_ptr() as u64;
        records[2] = vicki.as_ptr() as u64;
        records[5] = car.as_ptr() as u64;
        let in_use = vec![0b0010_0110u64];
        // A key's bucket is the key modulo the bucket count (2): the even keys in the first.
        // Number 2 with high bits set (only the low 22 count).
        let keys_a = vec![VICKI, CAR];
        let numbers_a = vec![(2u64 | 0x0040_0000) | 5 << 32];
        // Number 3 is not in use.
        let keys_b = vec![JASON, 0xdead];
        let numbers_b = vec![1u64 | 3 << 32];
        let refused_b = vec![5u64];
        // The "image": the globals, laid out as the title's are relative to each other.
        let mut image = vec![0u64; 0x400];
        let layout = Layout { stride: 0x08, records: 0x10, in_use: 0x18, map_count: 0x24, map_buckets: 0x28 };
        put(&mut image, layout.stride, &8u32.to_le_bytes());
        put(&mut image, layout.records, &(records.as_ptr() as u64).to_le_bytes());
        put(&mut image, layout.in_use, &(in_use.as_ptr() as u64).to_le_bytes());
        put(&mut image, layout.map_count, &2u32.to_le_bytes());
        // The first bucket refuses number 5.
        for (b, (keys, numbers, refused)) in [(&keys_a, &numbers_a, Some(&refused_b)), (&keys_b, &numbers_b, None)].into_iter().enumerate() {
            let bucket = layout.map_buckets + b * BUCKET;
            put(&mut image, bucket + 4, &2u32.to_le_bytes());
            put(&mut image, bucket + 8, &(keys.as_ptr() as u64).to_le_bytes());
            put(&mut image, bucket + 0x18, &(numbers.as_ptr() as u64).to_le_bytes());
            if let Some(refused) = refused {
                put(&mut image, bucket + 0x24, &1u32.to_le_bytes());
                put(&mut image, bucket + 0x28, &(refused.as_ptr() as u64).to_le_bytes());
            }
        }
        let base = image.as_ptr() as usize;
        World { _memory: vec![image, jason, vicki, car, records, in_use, keys_a, numbers_a, keys_b, numbers_b, refused_b], base, layout }
    }

    #[test]
    fn the_map_is_read_with_the_numbers_in_use_only() {
        let w = world();
        let all = models(w.base, w.layout);
        assert_eq!(all.iter().map(|m| (m.key, m.number, m.refused)).collect::<Vec<_>>(), [(VICKI, 2, false), (CAR, 5, true), (JASON, 1, false)]);
        assert_eq!(record_of(w.base, w.layout, NO_MODEL), None);
        assert_eq!(record_of(w.base, w.layout, 3), None);
    }

    #[test]
    fn a_known_model_is_found_by_its_key_and_another_by_its_names_hash() {
        let w = world();
        let find = |given: u64, name: &str| find(w.base, w.layout, given, name);
        // Vicki's key is known: no search.
        let (found, notes) = find(JASON, "cs_vicki");
        assert_eq!(found.map(|m| (m.key, m.number)), Some((VICKI, 2)), "{notes:?}");
        assert!(notes.iter().any(|n| n.contains("asked for by key") && n.ends_with("there")), "{notes:?}");
        assert_eq!(find(JASON, "key:0x9999aaaabbbbcccc").0.map(|m| m.number), Some(5));
        // A model with no known key: by its name's hash, where the title's own model keeps its.
        let (found, notes) = find(JASON, "kamacho");
        assert_eq!(found.map(|m| m.number), Some(5), "{notes:?}");
        assert!(notes.iter().any(|n| n.contains("[In(18)]")), "{notes:?}");
        assert_eq!(find(JASON, &format!("hash:{:08x}", name_hash("cs_vicki"))).0.map(|m| m.number), Some(2));
        // A name nothing has.
        let (none, notes) = find(JASON, "nobody");
        assert!(none.is_none() && notes.iter().any(|n| n.contains("no model's key or record")), "{notes:?}");
        // The title's own key unknown: still found, by searching the records.
        assert_eq!(find(7, "kamacho").0.map(|m| m.number), Some(5));
        // A known key that the map does not have.
        let (none, notes) = find(JASON, "player_lucia");
        assert!(none.is_none() && notes.iter().any(|n| n.contains("not in the map")), "{notes:?}");
    }

    #[test]
    fn a_key_is_looked_up_the_titles_way_and_a_model_must_be_a_peds() {
        let w = world();
        assert_eq!(lookup(w.base, w.layout, VICKI).map(|m| m.number), Some(2));
        assert_eq!(lookup(w.base, w.layout, CAR).map(|m| m.number), Some(5));
        // In the map with a number that is not in use, not in the map at all, and no key.
        assert_eq!(lookup(w.base, w.layout, 0xdead), None);
        assert_eq!(lookup(w.base, w.layout, 0x1234), None);
        assert_eq!(lookup(w.base, w.layout, 0), None);
        // Vicki's record is a ped's (type 6) and fits though her files are not loaded yet: the
        // title loads them itself. The car's record does not fit, loaded or not.
        let vicki = lookup(w.base, w.layout, VICKI).unwrap();
        assert_eq!(fits(vicki), (true, 0x40, TYPE_PED));
        assert_eq!(fits(lookup(w.base, w.layout, JASON).unwrap()), (true, 0x40 | LOADED, TYPE_PED));
        assert!(!fits(lookup(w.base, w.layout, CAR).unwrap()).0);
        assert!(!fits(Model { refused: true, ..vicki }).0);
    }

    #[test]
    fn a_peds_stored_place_becomes_a_place_in_the_world() {
        // x and y within a 32 m cell, z, then the two cell numbers as 16-bit integers.
        let mut stored = [0u8; 16];
        stored[0..4].copy_from_slice(&5.5f32.to_le_bytes());
        stored[4..8].copy_from_slice(&31.25f32.to_le_bytes());
        stored[8..12].copy_from_slice(&12.0f32.to_le_bytes());
        stored[12..14].copy_from_slice(&(-3i16).to_le_bytes());
        stored[14..16].copy_from_slice(&40i16.to_le_bytes());
        assert_eq!(world_place(&stored), [5.5 - 96.0, 31.25 + 1280.0, 12.0]);
        // The routine takes the model's own float off the height it is given, so it is added;
        // a float that is no height (not a number, or far too big) is left out.
        assert_eq!(place_for(&stored, -1.0), [-90.5, 1311.25, 11.0, 0.0]);
        assert_eq!(place_for(&stored, f32::NAN), [-90.5, 1311.25, 12.0, 0.0]);
        assert_eq!(place_for(&stored, 1.0e9), [-90.5, 1311.25, 12.0, 0.0]);
        // Cell (0, 0): the stored place is the place.
        stored[12..16].copy_from_slice(&[0; 4]);
        assert_eq!(world_place(&stored), [5.5, 31.25, 12.0]);
    }

    #[test]
    fn a_hash_one_pointer_on_or_in_the_key_is_found_too() {
        // A record that keeps its name's hash in what its pointer at 0x28 leads to, at 8.
        let mut named = vec![0u64; 0x40 / 8];
        put(&mut named, 8, &name_hash("cs_vicki").to_le_bytes());
        let mut record = vec![0u64; 0x400 / 8];
        put(&mut record, 0x28, &(named.as_ptr() as u64).to_le_bytes());
        let at = record.as_ptr() as usize;
        assert_eq!(places_of(at, name_hash("cs_vicki")), [Place::Through(0x28, 8)]);
        assert!(holds(at, Place::Through(0x28, 8), name_hash("cs_vicki")));
        assert!(!holds(at, Place::Through(0x28, 12), name_hash("cs_vicki")) && !holds(at, Place::In(0x28), name_hash("cs_vicki")));
        // A key that carries the hash in one of its halves; a key that is the hash is preferred.
        let hash = name_hash("some_ped");
        let low = Model { key: 0xabcd_0000_0000_0000 | u64::from(hash), number: 9, record: 0x10, refused: false };
        let whole = Model { key: u64::from(hash), number: 10, record: 0x10, refused: false };
        let other = Model { key: 0x1234, number: 11, record: 0x10, refused: false };
        assert_eq!(by_key(&[other, low], hash), [low]);
        assert_eq!(by_key(&[low, whole, other], hash), [whole]);
        assert!(by_key(&[other], hash).is_empty());
    }

    #[test]
    fn unreadable_memory_reads_as_nothing() {
        assert_eq!(mem::u64(8), None);
        assert_eq!(mem::u32(0xffff_8000_0000_0000), None);
        assert!(places_of(8, 0).is_empty());
    }

    #[test]
    fn what_is_asked_for_is_read() {
        assert!(matches!(asked("cs_vicki"), Asked::Key(VICKI)));
        assert!(matches!(asked("player_jason"), Asked::Key(JASON)));
        assert!(matches!(asked("some_ped"), Asked::Hash(h) if h == name_hash("some_ped")));
        assert!(matches!(asked("hash:13ee48c8"), Asked::Hash(0x13ee_48c8)));
        assert!(matches!(asked("key:0x10"), Asked::Key(0x10)));
        assert_eq!(name_hash("cs_vicki"), 0x13ee_48c8);
        assert_eq!(name_hash("player_jason"), 0x072b_3ff4);
    }
}
