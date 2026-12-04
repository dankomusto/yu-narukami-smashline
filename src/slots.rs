/// Lucina costume slots that get Yu's moveset: the added slots c08-c11.
///
/// To put Yu on more slots, add them here (e.g. `&[8, 9]`), rebuild, and generate the
/// files for each extra slot with `tools/make_slot.py`. The per-slot motion_list patch
/// (`engine/motion_patch.rs`) reads this same list.
pub const YU_SLOTS: &[usize] = &[8, 9, 10, 11];

/// smashline costume handle for `YU_SLOTS`.
pub fn costume() -> smashline::Costume {
    smashline::Costume::from_vec(YU_SLOTS.to_vec())
}
