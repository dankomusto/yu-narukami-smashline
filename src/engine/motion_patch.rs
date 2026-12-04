//! Per-slot motion_list.bin patching.
//!
//! WuBor applies Yu's `motion_patch.yaml` with `runtime-motion-patcher`, which patches the
//! motion list of *every* Lucina costume. That would change vanilla Lucina's motion data
//! (script remaps, loop/move flags, intangibility frames, cancel frames), so this module
//! does the same patch but registers it only for Yu's slot(s) from `crate::slots`.
//!
//! The ARCropolis callback/patch flow mirrors runtime-motion-patcher's uncached path.

use std::{
    collections::BTreeMap,
    io::Cursor,
    sync::atomic::{AtomicBool, Ordering},
};

use hash40::Hash40;
use motion_patch::{MotionMapExt, MotionPatch};
use skyline::libc::c_char;

const PATCH_YAML: &str = include_str!("motion_patch.yaml");

/// Used if the vanilla c00 size cannot be looked up. The largest vanilla motion list is
/// well under this.
const FALLBACK_BASE_SIZE: usize = 0x20000;
const SIZE_SLACK: usize = 0x100;

#[allow(improper_ctypes)]
extern "C" {
    fn arcrop_register_callback(
        hash: Hash40,
        length: usize,
        cb: extern "C" fn(Hash40, *mut u8, usize, &mut usize) -> bool,
    ) -> bool;
    fn arcrop_load_file(hash: Hash40, buf: *mut u8, buf_len: usize, out_size: &mut usize) -> bool;
    fn arcrop_get_decompressed_size(hash: Hash40, out_size: &mut usize) -> bool;

    fn change_version_string(arg: u64, string: *const c_char);
}

fn parse_patch() -> Option<BTreeMap<Hash40, MotionPatch>> {
    match serde_yaml::from_str::<BTreeMap<Hash40, MotionPatch>>(PATCH_YAML) {
        Ok(patch) => Some(patch),
        Err(err) => {
            println!("[yu_narukami] Could not parse built-in motion patch: {}", err);
            None
        }
    }
}

/// Same upper bound runtime-motion-patcher uses for how much a patch can grow a list.
fn patch_growth(patch: &BTreeMap<Hash40, MotionPatch>) -> usize {
    patch
        .values()
        .filter(|entry| !entry.remove)
        .map(|entry| {
            const FIXED: usize = 8 + 8 + 2 + 1 + 1 + 4 + 3 + 4;
            const ANIMATIONS: usize = 3 * 9;
            let scripts = entry.scripts.as_ref().map_or(0, |s| s.len()) * 8;
            FIXED + ANIMATIONS + scripts
        })
        .sum()
}

fn vanilla_size(hash: Hash40) -> Option<usize> {
    let mut size = 0usize;
    unsafe { arcrop_get_decompressed_size(hash, &mut size) }
        .then_some(size)
        .filter(|s| *s != 0)
}

fn register() {
    let Some(patch) = parse_patch() else {
        return;
    };
    let growth = patch_growth(&patch);
    let c00_size = vanilla_size(Hash40::new("fighter/lucina/motion/body/c00/motion_list.bin"));

    for slot in crate::slots::YU_SLOTS.iter() {
        let path = format!("fighter/lucina/motion/body/c{:02}/motion_list.bin", slot);
        let hash = Hash40::new(&path);
        let base = vanilla_size(hash)
            .or(c00_size)
            .unwrap_or(FALLBACK_BASE_SIZE)
            .max(c00_size.unwrap_or(0));
        let size = (base + growth + SIZE_SLACK).next_multiple_of(0x10);
        let ok = unsafe { arcrop_register_callback(hash, size, callback) };
        if !ok {
            println!("[yu_narukami] Could not register motion patch for {}", path);
        }
    }
}

#[allow(improper_ctypes_definitions)]
extern "C" fn callback(hash: Hash40, ptr: *mut u8, size: usize, out_size: &mut usize) -> bool {
    // arcrop_load_file below re-enters this callback for the same hash; returning false
    // there makes ARCropolis load the file normally.
    static RECURSION_GUARD: AtomicBool = AtomicBool::new(false);
    if RECURSION_GUARD.swap(true, Ordering::SeqCst) {
        return false;
    }
    let handled = unsafe { patch_into(hash, ptr, size, out_size) };
    RECURSION_GUARD.store(false, Ordering::SeqCst);
    handled
}

unsafe fn patch_into(hash: Hash40, ptr: *mut u8, size: usize, out_size: &mut usize) -> bool {
    let mut base_size = 0usize;
    if !arcrop_load_file(hash, ptr, size, &mut base_size) || base_size == 0 {
        println!("[yu_narukami] No base motion list for {}", hash);
        return false;
    }

    // From here on the buffer already holds the unpatched list, so every failure path
    // hands that back to the game instead of failing the load.
    let base = std::slice::from_raw_parts(ptr, base_size).to_vec();
    *out_size = base_size;

    let mut mlist = match motion_lib::read_stream(&mut Cursor::new(base)) {
        Ok(list) => list,
        Err(err) => {
            println!("[yu_narukami] Could not parse motion list {}: {:?}", hash, err);
            return true;
        }
    };

    let Some(patch) = parse_patch() else {
        return true;
    };
    patch.apply(&mut mlist);

    let mut data = Cursor::new(vec![]);
    if let Err(err) = motion_lib::write_stream(&mut data, &mlist) {
        println!("[yu_narukami] Could not write motion list {}: {:?}", hash, err);
        return true;
    }
    let data = data.into_inner();
    if data.len() > size {
        println!(
            "[yu_narukami] Patched motion list {} is {:#x} bytes but only {:#x} were reserved; using unpatched list",
            hash,
            data.len(),
            size
        );
        return true;
    }

    std::slice::from_raw_parts_mut(ptr, data.len()).copy_from_slice(&data);
    *out_size = data.len();
    true
}

/// Same trigger WuBor uses for its motion patcher: the title screen version string is
/// built once ARCropolis' file system is fully up, and before any fighter is loaded.
#[skyline::hook(replace = change_version_string)]
fn change_version_string_hook(arg: u64, string: *const c_char) {
    static REGISTERED: AtomicBool = AtomicBool::new(false);
    if !REGISTERED.swap(true, Ordering::SeqCst) {
        register();
    }
    call_original!(arg, string)
}

pub fn install() {
    skyline::install_hooks!(change_version_string_hook);
}
