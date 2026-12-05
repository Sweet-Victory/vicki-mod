//! "Lucia wears": Lucia stays Lucia (her model, animations, phone, story state) and is dressed in
//! another model's look. Ported from the Vicky mod's `playermodel.rs` (alpha 3.2), the part the
//! released mod uses; the old model swap is left out. Game build 1.0.2.1; addresses are offsets
//! from the image's base (RVAs from the preferred base 0x140000000).
//!
//! Wherever a ped of Lucia's model is dressed (`+0x2778520` dresses one that exists,
//! `+0xdc3fb0` builds one dressed), the appearance handed over is replaced by the other model's
//! look. The look's files are asked for with `+0x5bafa20`, again in every session. A change of
//! the look, or of the mod on/off, asks the game to dress the player at once through
//! `+0x19e4e60`; that happens on the game's own thread, in the every-frame hook.

use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::Relaxed};

use crate::hook::{self, Patch, Regs};
use crate::mem;
use crate::settings::{self, Wardrobe};

fn say(text: std::fmt::Arguments) {
    crate::log(&text.to_string());
}

/// Where the game keeps its models: a key-to-number map and the models' records.
const MAP_COUNT: usize = 0x076d_5cd4;
const MAP_BUCKETS: usize = 0x076d_5cd8;
const IN_USE: usize = 0x076d_5cc0;
const RECORDS: usize = 0x076d_5c98;
const STRIDE: usize = 0x076d_5ca0;
const BUCKET: usize = 0x58;
const NO_MODEL: u32 = 0x3f_ffff;

const LOCAL_PLAYER: usize = 0x0ab5_6e38;
/// The make-the-player routine: `push rsi; push rdi; push rbx; sub rsp, 0x1c0`.
const CREATE_PLAYER: usize = 0x0267_38d0;
const CREATE_PLAYER_PROLOGUE: [u8; 10] = [0x56, 0x57, 0x53, 0x48, 0x81, 0xEC, 0xC0, 0x01, 0x00, 0x00];
const APPLY_OUTFIT: usize = 0x0277_8520;
const APPLY_OUTFIT_PROLOGUE: [u8; 19] = [0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xEC, 0x08, 0x01, 0x00, 0x00];
const BUILD_PED: usize = 0x00dc_3fb0;
const BUILD_PED_PROLOGUE: [u8; 14] = [0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x60];
/// The call of the dress routine in the game's wrapper `+0x19e4e60`.
const WRAPPER_DRESS_SITE: usize = 0x019e_4ec8;
/// The game's every-frame removal of peds: `call +0xc4ce10` at `+0x21f1fe4`.
const EVERY_FRAME_SITE: usize = 0x021f_1fe4;
const EVERY_FRAME_TARGET: usize = 0x00c4_ce10;
const DEFAULT_LOOK: usize = 0x05b5_6080;
const LOAD_LOOK: usize = 0x05ba_fa20;
const OUTFIT_RECORD_OF: usize = 0x0277_8940;
const DRESS: usize = 0x019e_4e60;
/// Where a model record keeps the hash its outfits are filed under.
const RECORD_WARDROBE: usize = 0x21c;

pub const VICKI_KEY: u64 = 0x6307_3d1e_e4a0_783a;
const LUCIA_KEY: u64 = 0x6b13_b6b4_3f95_9856;

/// Lucia's own body parts (bodypart components of her wardrobe that cs_vicki's has not).
#[rustfmt::skip]
const LUCIA_BODY: [u32; 28] = [
    0x0156_dbab, 0x06be_d6f8, 0x07d2_7af3, 0x144e_6ee3, 0x1c2a_333b, 0x1da9_07af, 0x202c_c73f, 0x343c_3d48,
    0x4086_335a, 0x492e_ee75, 0x4940_0ca6, 0x5ba5_864b, 0x5ca5_6403, 0x5f68_91a8, 0x6675_a3a8, 0x998d_7603,
    0x9b09_8d4e, 0xa4ee_28a8, 0xabc6_37da, 0xb669_3d58, 0xc4a5_0ff5, 0xc692_bc3f, 0xcd0b_9b15, 0xdc18_0dce,
    0xdd50_0b66, 0xdde9_3772, 0xf058_5a87, 0xf4bb_0664,
];

static BASE: AtomicUsize = AtomicUsize::new(0);
static WEARS_KEY: AtomicU64 = AtomicU64::new(0);
static WEARS_LOOK: AtomicUsize = AtomicUsize::new(0);
static WEARS_FILED: AtomicUsize = AtomicUsize::new(0);
static WEARS_LUCIA_RECORD: AtomicUsize = AtomicUsize::new(0);
static WEARS_LUCIA_NUMBER: AtomicUsize = AtomicUsize::new(NO_MODEL as usize);
static WEARS_OWN_LOOK: AtomicUsize = AtomicUsize::new(0);
static WEARS_READY: AtomicBool = AtomicBool::new(false);
static WEARS_BUSY: AtomicBool = AtomicBool::new(false);
static WEARS_SAID: AtomicU64 = AtomicU64::new(0);
/// Cleared when a session starts: the look's files are then asked for again.
static WEARS_LOADED: AtomicBool = AtomicBool::new(true);
static WEARS_LAST: std::sync::Mutex<Option<((u64, [u8; 12], u8, u32), std::time::Instant)>> = std::sync::Mutex::new(None);
static WEARS_SKIPPED: AtomicU64 = AtomicU64::new(0);
const WEARS_RUN: std::time::Duration = std::time::Duration::from_millis(1000);
static AUTO_SEEN: std::sync::Mutex<Vec<(u32, u32, Option<bool>)>> = std::sync::Mutex::new(Vec::new());
/// Set while our own code runs on the game's thread in the every-frame hook.
static IN_TICK: AtomicBool = AtomicBool::new(false);
static TICKS: AtomicU64 = AtomicU64::new(0);
static LOOK_SEEN: AtomicUsize = AtomicUsize::new(usize::MAX);
static RESTORE_SEEN: AtomicUsize = AtomicUsize::new(2);

fn at(rva: usize) -> usize {
    BASE.load(Relaxed) + rva
}

#[derive(Clone, Copy)]
struct Model {
    number: u32,
    record: usize,
}

fn record_of(number: u32) -> Option<usize> {
    if number == NO_MODEL {
        return None;
    }
    let in_use = mem::u64(at(IN_USE))? as usize;
    if mem::u8(in_use + (number >> 3) as usize)? >> (number & 7) & 1 == 0 {
        return None;
    }
    let records = mem::u64(at(RECORDS))? as usize;
    let stride = mem::u32(at(STRIDE))? as usize;
    if records == 0 {
        return None;
    }
    let record = mem::u64(records + number as usize * stride)? as usize;
    (record != 0).then_some(record)
}

/// The model of `key`, the way the game's own lookup goes through its map.
fn lookup(key: u64) -> Option<Model> {
    let buckets = u64::from(mem::u32(at(MAP_COUNT))?);
    if key == 0 || buckets == 0 {
        return None;
    }
    let bucket = at(MAP_BUCKETS) + (key % buckets) as usize * BUCKET;
    let entries = (mem::u32(bucket + 4)? as usize).min(1 << 20);
    let (keys, numbers) = (mem::u64(bucket + 8)? as usize, mem::u64(bucket + 0x18)? as usize);
    let i = (0..entries).find(|&i| mem::u64(keys + i * 8) == Some(key))?;
    let number = mem::u32(numbers + i * 4)? & NO_MODEL;
    Some(Model { number, record: record_of(number)? })
}

fn local_player() -> u64 {
    mem::u64(at(LOCAL_PLAYER)).unwrap_or(0)
}

type DefaultLook = unsafe extern "C" fn(*mut u8, u32, u32);
type LoadLook = unsafe extern "C" fn(*mut u8, u32, *const u8, u8);
type OutfitRecordOf = unsafe extern "C" fn(*const u8) -> u64;
type Dress = unsafe extern "C" fn(u64, *const u8, u8, u64, *const u8, *const u8) -> u8;

/// The game's routines this calls, on its own threads, with the arguments its own code gives them.
fn default_look() -> DefaultLook {
    unsafe { std::mem::transmute(at(DEFAULT_LOOK)) }
}
fn load_look() -> LoadLook {
    unsafe { std::mem::transmute(at(LOAD_LOOK)) }
}

/// Takes the other model's look, once both models are in the game's map, and has the game load
/// that look's files for Lucia's model.
fn wears_ready() -> bool {
    if WEARS_READY.load(Relaxed) {
        return true;
    }
    if WEARS_BUSY.swap(true, Relaxed) {
        return false;
    }
    let ready = (|| {
        let other = lookup(WEARS_KEY.load(Relaxed))?;
        let lucia = lookup(LUCIA_KEY)?;
        let filed = mem::u32(other.record + RECORD_WARDROBE)?;
        let look: &'static mut [u8; 16] = Box::leak(Box::new([0u8; 16]));
        // SAFETY: the game's routine that fills a model's default appearance, 16 bytes of ours.
        unsafe { default_look()(look.as_mut_ptr(), other.number, settings::look() as u32) };
        if u32::from_le_bytes([look[4], look[5], look[6], look[7]]) != filed {
            say(format_args!("Lucia wears: the other model's appearance {:02x?} is not filed under its own {filed:#010x}: off", &look[..12]));
            WEARS_KEY.store(0, Relaxed);
            return None;
        }
        let own: &'static mut [u8; 16] = Box::leak(Box::new([0u8; 16]));
        // SAFETY: as above, for Lucia's own model and its default look.
        unsafe { default_look()(own.as_mut_ptr(), lucia.number, 0) };
        WEARS_OWN_LOOK.store(own.as_ptr() as usize, Relaxed);
        let out: &'static mut [u8; 0x40] = Box::leak(Box::new([0u8; 0x40]));
        // SAFETY: the game's loader with the arguments its make-the-player routine gives it.
        unsafe { load_look()(out.as_mut_ptr(), lucia.number, look.as_ptr(), 1) };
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
            settings::look()
        ));
        Some(())
    })()
    .is_some();
    WEARS_READY.store(ready, Relaxed);
    WEARS_BUSY.store(false, Relaxed);
    ready
}

/// Asks the game to dress the player (if a ped of Lucia's model) in `look` at once.
fn dress_player(look: usize, what: &str) {
    let player = local_player();
    if player == 0 || mem::u64(player as usize + 0x20) != Some(WEARS_LUCIA_RECORD.load(Relaxed) as u64) {
        say(format_args!("  the player is not a ped of Lucia's model now: it shows when the game next dresses her"));
        return;
    }
    // SAFETY: two of the game's routines with the arguments its own code gives them.
    let (record_of, dress): (OutfitRecordOf, Dress) = unsafe { (std::mem::transmute(at(OUTFIT_RECORD_OF)), std::mem::transmute(at(DRESS))) };
    // SAFETY: as above, on the game's own thread.
    let record = unsafe { record_of(look as *const u8) } as usize;
    let Some(token) = mem::u64(record + 0x3d8).filter(|_| record >= 0x1_0000) else {
        say(format_args!("  the outfit record of {what} was not found: it shows when the game next dresses her"));
        return;
    };
    let blocks = [[0u8; 32]; 2];
    // SAFETY: as above; the blocks are ours and empty.
    let done = unsafe { dress(player, look as *const u8, 2, token, blocks[0].as_ptr(), blocks[1].as_ptr()) };
    say(format_args!("  the game was asked to dress the player's ped at {player:#x} in {what}: {}", if done != 0 { "taken" } else { "refused" }));
}

/// After a change of the look: the other model's look of that number is taken into the same
/// 16 bytes, its files asked for, and the player dressed in it at once.
fn wears_look_changed() {
    let look = WEARS_LOOK.load(Relaxed);
    if WEARS_KEY.load(Relaxed) == 0 || look == 0 || !WEARS_READY.load(Relaxed) || settings::restore() {
        return;
    }
    let (Some(other), Some(lucia)) = (lookup(WEARS_KEY.load(Relaxed)), lookup(LUCIA_KEY)) else {
        return;
    };
    let mut new = [0u8; 16];
    // SAFETY: as in `wears_ready`.
    unsafe { default_look()(new.as_mut_ptr(), other.number, settings::look() as u32) };
    let filed = mem::u32(other.record + RECORD_WARDROBE).unwrap_or(0);
    if u32::from_le_bytes([new[4], new[5], new[6], new[7]]) != filed {
        say(format_args!("Lucia wears: the other model has no look {}: the look stays as it is", settings::look()));
        return;
    }
    WEARS_FILED.store(filed as usize, Relaxed);
    // SAFETY: the 16 bytes `wears_ready` leaked for this, written on the game's own thread.
    unsafe { std::ptr::copy_nonoverlapping(new.as_ptr(), look as *mut u8, 12) };
    let out: &'static mut [u8; 0x40] = Box::leak(Box::new([0u8; 0x40]));
    // SAFETY: the game's loader with the arguments its make-the-player routine gives it.
    unsafe { load_look()(out.as_mut_ptr(), lucia.number, look as *const u8, 1) };
    say(format_args!("Lucia wears: the look is now {:02x?} (look {})", &new[..12], settings::look()));
    dress_player(look, "the other look");
}

/// After the mod was turned off or on: off, the player is dressed in Lucia's own default look at
/// once; on again, as a change of the look.
fn wears_restore_changed(restoring: bool) {
    if WEARS_KEY.load(Relaxed) == 0 || !WEARS_READY.load(Relaxed) {
        return;
    }
    if !restoring {
        wears_look_changed();
        return;
    }
    let own = WEARS_OWN_LOOK.load(Relaxed);
    if own == 0 {
        return;
    }
    let out: &'static mut [u8; 0x40] = Box::leak(Box::new([0u8; 0x40]));
    // SAFETY: as in `wears_ready`.
    unsafe { load_look()(out.as_mut_ptr(), WEARS_LUCIA_NUMBER.load(Relaxed) as u32, own as *const u8, 1) };
    dress_player(own, "Lucia's own default look");
}

/// Has the game load the look's files for Lucia's model if this session has not yet.
fn wears_loaded() {
    if WEARS_LOADED.swap(true, Relaxed) {
        return;
    }
    let look = if settings::restore() { WEARS_OWN_LOOK.load(Relaxed) } else { WEARS_LOOK.load(Relaxed) };
    if look == 0 {
        return;
    }
    let out: &'static mut [u8; 0x40] = Box::leak(Box::new([0u8; 0x40]));
    // SAFETY: as in `wears_ready`.
    unsafe { load_look()(out.as_mut_ptr(), WEARS_LUCIA_NUMBER.load(Relaxed) as u32, look as *const u8, 1) };
    say(format_args!("Lucia wears: a new session: the look's files were asked for again"));
}

/// The look to put on in place of `appearance`, if any.
fn worn(appearance: u64) -> Option<u64> {
    if appearance < 0x1_0000 {
        return None;
    }
    let filed = mem::u32(appearance as usize + 4)?;
    let composed = mem::u8(appearance as usize + 8).is_some_and(|k| k & 0xf == 3);
    if settings::restore() {
        let own = WEARS_OWN_LOOK.load(Relaxed) as u64;
        return (composed && own != 0 && lucias_body(appearance) == Some(false)).then_some(own);
    }
    if composed {
        match settings::wardrobe() {
            Wardrobe::On => return None,
            Wardrobe::Auto if !lucias_body(appearance).unwrap_or(false) => return None,
            _ => {}
        }
    }
    (filed as usize != WEARS_FILED.load(Relaxed)).then(|| WEARS_LOOK.load(Relaxed) as u64)
}

/// Whether the composed look at `asked` holds one of Lucia's own body parts, read with the
/// game's own composer under its lock. `None`: not readable.
fn lucias_body(asked: u64) -> Option<bool> {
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
    // SAFETY: the game's routines (see playermodel.rs), with the arguments read for them.
    let (alloc, release, clear, add_look, get, lock, unlock): (Alloc, OnState, OnState, AddLook, Get, Lock, Lock) = unsafe {
        (
            std::mem::transmute(at(0x01ad_8d40)),
            std::mem::transmute(at(0x01ad_8a70)),
            std::mem::transmute(at(0x0277_50b0)),
            std::mem::transmute(at(0x0277_5560)),
            std::mem::transmute(at(0x0277_2490)),
            std::mem::transmute(at(0x0000_4b40)),
            std::mem::transmute(at(0x04d9_dab0)),
        )
    };
    let the_lock = at(0x0789_5ab8);
    let (mut state, mut reused) = (0u32, 0u8);
    let mut pieces: Option<Vec<u32>> = None;
    // SAFETY: on the game's own thread, at a request to dress Lucia; the lock is taken and left
    // as the game's composing routine does, and the state is ours until given back.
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
    say(format_args!(
        "VICKI WARDROBE {}: composed look id {id:#010x} filed {filed:#010x}: {} pieces, Lucia's own body among them: {:?}",
        if settings::restore() { "restore" } else { "auto" },
        pieces.as_ref().map_or(0, Vec::len),
        hers
    ));
    if let Ok(mut seen) = AUTO_SEEN.lock() {
        if seen.len() < 4096 {
            seen.push((id, filed, hers));
        }
    }
    hers
}

fn wears_said(what: &str, appearance: u64, ped: u64, asker: u64) {
    let n = WEARS_SAID.fetch_add(1, Relaxed);
    if n >= 20_000 {
        return;
    }
    say(format_args!(
        "Lucia wears: {what} (look id {:#010x} filed {:#010x} kind {:#010x}; ped {ped:#x}; asked from game+{:#x}; time {})",
        mem::u32(appearance as usize).unwrap_or(0),
        mem::u32(appearance as usize + 4).unwrap_or(0),
        mem::u32(appearance as usize + 8).unwrap_or(0),
        asker.wrapping_sub(BASE.load(Relaxed) as u64),
        n + 1
    ));
}

/// Entry of the routine that dresses a ped that exists: `rcx` the ped, `rdx` the appearance.
unsafe extern "C" fn outfit_entered(regs: *mut Regs) {
    let regs = unsafe { &mut *regs };
    if WEARS_KEY.load(Relaxed) == 0 || regs.rcx < 0x1_0000 || !wears_ready() {
        return;
    }
    if mem::u64(regs.rcx as usize + 0x20) != Some(WEARS_LUCIA_RECORD.load(Relaxed) as u64) {
        return;
    }
    match worn(regs.rdx) {
        Some(look) => {
            wears_loaded();
            wears_said(if settings::restore() { "a ped of Lucia's model is dressed in Lucia's own default look" } else { "a ped of Lucia's model is dressed in the other look" }, regs.rdx, regs.rcx, regs.ret);
            regs.rdx = look;
        }
        None => wears_said("a ped of Lucia's model is dressed in a look left as it is", regs.rdx, regs.rcx, regs.ret),
    }
}

/// Before the dress call in the game's wrapper: a repeat of the last replaced request for the
/// same ped within a second is answered "done" (`rax` = 1) and left out.
unsafe extern "C" fn dress_called(regs: *mut Regs) {
    let regs = unsafe { &mut *regs };
    regs.rax = 0;
    if WEARS_KEY.load(Relaxed) == 0 || regs.rcx < 0x1_0000 || !wears_ready() {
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
    if let Some((before, when)) = last.as_ref() {
        if *before == asked && now.duration_since(*when) < WEARS_RUN {
            regs.rax = 1;
            let n = WEARS_SKIPPED.fetch_add(1, Relaxed) + 1;
            if n == 1 || n % 1000 == 0 {
                say(format_args!("Lucia wears: a repeat of the last request for the same ped was left out ({n} so far)"));
            }
        }
    }
    *last = Some((asked, now));
}

/// Entry of the routine that builds a ped dressed: `ecx` the model number, `rdx` the appearance.
unsafe extern "C" fn build_entered(regs: *mut Regs) {
    let regs = unsafe { &mut *regs };
    if WEARS_KEY.load(Relaxed) == 0 || !wears_ready() {
        return;
    }
    if (regs.rcx as u32 & NO_MODEL) as usize != WEARS_LUCIA_NUMBER.load(Relaxed) {
        return;
    }
    if let Some(look) = worn(regs.rdx) {
        wears_loaded();
        wears_said(if settings::restore() { "a ped of Lucia's model is built in Lucia's own default look" } else { "a ped of Lucia's model is built in the other look" }, regs.rdx, 0, regs.ret);
        regs.rdx = look;
    }
}

/// Entry of the make-the-player routine (a session starts): the look's files are asked for anew.
unsafe extern "C" fn create_entered(_regs: *mut Regs) {
    if IN_TICK.load(Relaxed) {
        return;
    }
    WEARS_LOADED.store(false, Relaxed);
    if let Ok(mut last) = WEARS_LAST.lock() {
        *last = None;
    }
    if let Ok(mut seen) = AUTO_SEEN.lock() {
        seen.clear();
    }
}

/// Before the game's every-frame removal of peds, on its own thread: acts on a change of the
/// look or of the mod on/off.
unsafe extern "C" fn tick(_regs: *mut Regs) {
    if TICKS.fetch_add(1, Relaxed) == 0 {
        say(format_args!("the every-frame hook runs"));
    }
    if IN_TICK.swap(true, Relaxed) {
        return;
    }
    let restoring = settings::restore() as usize;
    let before = RESTORE_SEEN.swap(restoring, Relaxed);
    if before != 2 && before != restoring {
        say(format_args!("VICKY MOD is now {}", if restoring == 1 { "OFF: she is Lucia" } else { "ON" }));
        wears_restore_changed(restoring == 1);
    }
    let look = settings::look();
    let seen = LOOK_SEEN.swap(look, Relaxed);
    if seen != usize::MAX && seen != look {
        say(format_args!("VICKI LOOK is now {look}"));
        wears_look_changed();
    }
    IN_TICK.store(false, Relaxed);
}

/// Places the hooks, all at once with the game's other threads held. `key` is the model whose
/// look Lucia wears.
pub fn install(base: usize, key: u64) -> Result<(), String> {
    BASE.store(base, Relaxed);
    WEARS_KEY.store(key, Relaxed);
    LOOK_SEEN.store(settings::look(), Relaxed);
    let patches: Vec<Patch> = vec![
        hook::hook_entry(base + APPLY_OUTFIT, &APPLY_OUTFIT_PROLOGUE, outfit_entered, "dress hook")?,
        hook::hook_entry(base + BUILD_PED, &BUILD_PED_PROLOGUE, build_entered, "build hook")?,
        // The call site is checked against the routine's address, so it is made before the
        // entry above is written (the call's bytes do not change).
        hook::redirect_call(base + WRAPPER_DRESS_SITE, base + APPLY_OUTFIT, dress_called, true, "repeat filter")?,
        hook::hook_entry(base + CREATE_PLAYER, &CREATE_PLAYER_PROLOGUE, create_entered, "session hook")?,
        hook::redirect_call(base + EVERY_FRAME_SITE, base + EVERY_FRAME_TARGET, tick, false, "every-frame hook")?,
    ];
    hook::write_live(&patches)?;
    say(format_args!("Lucia wears: {} hooks placed (dress, build, repeat filter, session, every frame)", patches.len()));
    Ok(())
}

/// Whether the bytes at every hook's place are as this game build has them (the runtime may
/// still be setting the code up right after the image appears).
pub fn code_ready(base: usize) -> bool {
    let check = |rva: usize, bytes: &[u8]| {
        let mut b = vec![0u8; bytes.len()];
        mem::bytes(base + rva, &mut b) && b == bytes
    };
    let call = |site: usize, target: usize| {
        let mut b = [0u8; 5];
        mem::bytes(base + site, &mut b) && hook::is_call_to(&b, base + site, base + target)
    };
    check(APPLY_OUTFIT, &APPLY_OUTFIT_PROLOGUE)
        && check(BUILD_PED, &BUILD_PED_PROLOGUE)
        && check(CREATE_PLAYER, &CREATE_PLAYER_PROLOGUE)
        && call(WRAPPER_DRESS_SITE, APPLY_OUTFIT)
        && call(EVERY_FRAME_SITE, EVERY_FRAME_TARGET)
}
