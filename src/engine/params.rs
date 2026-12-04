//! Per-slot fighter params.
//!
//! WuBor ships Yu's param changes as `fighter/lucina/param/vl.prcxml`, which edits
//! Lucina's vl.prc for every slot. Here the same values are returned only for Yu's
//! slot(s) by hooking WorkModule::get_param_float, which is what the game's status
//! scripts use to read them.
//!
//! Not portable this way (they are read by engine code, not get_param): the vl.prcxml
//! `hit_data` part changes and `cliff_hang_data` ledge-grab box. Yu's slot uses
//! Lucina's values for those.

use smash::{
    app::{lua_bind::*, *},
    hash40,
    lib::lua_const::*,
};

const PARAM_SPECIAL_N: u64 = hash40("param_special_n");
const PARAM_SPECIAL_HI: u64 = hash40("param_special_hi");
const PARAM_SPECIAL_LW: u64 = hash40("param_special_lw");

/// (param, sub-param, value) from WuBor's fighter/lucina/param/vl.prcxml
const YU_PARAMS_FLOAT: &[(u64, u64, f32)] = &[
    (PARAM_SPECIAL_N, hash40("charge_frame_max"), 49.0),
    (PARAM_SPECIAL_N, hash40("attack_power_mul_max"), 1.0),
    (PARAM_SPECIAL_HI, hash40("dir_cont_value"), 1.0),
    (PARAM_SPECIAL_HI, hash40("accel_y"), 0.01),
    (PARAM_SPECIAL_LW, hash40("shield_size"), 0.0),
];

fn yu_param_float(parent: u64, child: u64) -> Option<f32> {
    YU_PARAMS_FLOAT
        .iter()
        .find(|entry| entry.0 == parent && entry.1 == child)
        .map(|entry| entry.2)
}

fn is_overridden_parent(parent: u64) -> bool {
    parent == PARAM_SPECIAL_N || parent == PARAM_SPECIAL_HI || parent == PARAM_SPECIAL_LW
}

unsafe fn is_yu(module_accessor: *mut BattleObjectModuleAccessor) -> bool {
    if utility::get_category(&mut *module_accessor) != *BATTLE_OBJECT_CATEGORY_FIGHTER
    || utility::get_kind(&mut *module_accessor) != *FIGHTER_KIND_LUCINA {
        return false;
    }
    let color = WorkModule::get_int(module_accessor, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR);
    color >= 0 && crate::slots::YU_SLOTS.contains(&(color as usize))
}

#[skyline::hook(replace = WorkModule::get_param_float)]
unsafe fn get_param_float_replace(
    module_accessor: *mut BattleObjectModuleAccessor,
    parent_param: u64,
    child_param: u64,
) -> f32 {
    // Cheap hash check first: this function is called constantly by every fighter.
    if is_overridden_parent(parent_param) && is_yu(module_accessor) {
        if let Some(value) = yu_param_float(parent_param, child_param) {
            return value;
        }
    }
    original!()(module_accessor, parent_param, child_param)
}

pub fn install() {
    skyline::install_hooks!(get_param_float_replace);
}
