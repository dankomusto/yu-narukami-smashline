// Pieces of The WuBor Patch's *global* engine that Yu's moveset depends on, re-created
// so they only ever run for Yu's costume slot.
//
// Upstream, WuBor rewrites the game's common status scripts (attack, tilts, smashes,
// dash attack, aerials) for every fighter and calls `CustomCancelManager::execute_cancel`
// from inside them. Shipping those rewrites would change every character in the game, so
// this port runs the same cancel check from Yu's per-frame line callback instead, and
// only for the common statuses Yu registers cancel data for.

use super::*;

/// Verbatim from WuBor `fighters/common/src/frame.rs`.
/// Records the status frame a hit/shield connected on, which `FGCModule::check_cancel_window`
/// uses for its 20-frame cancel window.
pub unsafe extern "C" fn hit_cancel_frame_set(fighter: &mut L2CFighterCommon) {
    let frame = fighter.global_table[STATUS_FRAME].get_f32();
    let hit_frame = VarModule::get_float(fighter.module_accessor, vars::fighter::status::float::HIT_FRAME);

    if frame < hit_frame {
        VarModule::set_float(fighter.module_accessor, vars::fighter::status::float::HIT_FRAME, 0.0);
    }

    if hit_frame == 0.0 {
        if AttackModule::is_infliction_status(fighter.module_accessor, *COLLISION_KIND_MASK_HIT)
        || AttackModule::is_infliction_status(fighter.module_accessor, *COLLISION_KIND_MASK_SHIELD) {
            VarModule::set_float(fighter.module_accessor, vars::fighter::status::float::HIT_FRAME, frame);
        }
    }

    if AttackModule::is_infliction(fighter.module_accessor, *COLLISION_KIND_MASK_HIT)
    || AttackModule::is_infliction(fighter.module_accessor, *COLLISION_KIND_MASK_SHIELD)
    && frame != hit_frame {
        VarModule::set_float(fighter.module_accessor, vars::fighter::status::float::HIT_FRAME, frame);
    }
}

/// Runs Yu's custom cancels (see `cancel.rs`) for moves that use the game's own common
/// status scripts. Yu's custom status scripts (Up B, Neutral B end, Raging Lion, etc.)
/// already call `execute_cancel` themselves, so they are not listed here.
pub unsafe fn common_status_cancels(fighter: &mut L2CFighterCommon) {
    let status = fighter.global_table[STATUS_KIND].get_i32();
    if ![
        *FIGHTER_STATUS_KIND_ATTACK,
        *FIGHTER_STATUS_KIND_ATTACK_DASH,
        *FIGHTER_STATUS_KIND_ATTACK_S3,
        *FIGHTER_STATUS_KIND_ATTACK_HI3,
        *FIGHTER_STATUS_KIND_ATTACK_LW3,
        *FIGHTER_STATUS_KIND_ATTACK_S4,
        *FIGHTER_STATUS_KIND_ATTACK_HI4,
        *FIGHTER_STATUS_KIND_ATTACK_LW4,
        *FIGHTER_STATUS_KIND_ATTACK_AIR
    ].contains(&status) {
        return;
    }
    // Nothing has connected on the first frame of a status, and once the move is
    // actionable the vanilla main loop already handles every transition.
    if StatusModule::is_changing(fighter.module_accessor)
    || CancelModule::is_enable_cancel(fighter.module_accessor) {
        return;
    }
    // smashline runs Main line callbacks *after* the status main. Skip the frames where
    // that main has just queued its own transition, so a cancel never overrides it:
    // aerials that just landed (-> landing lag), grounded moves that just left the
    // ground (-> fall), and dash attack's Big Gamble follow-up.
    let situation = fighter.global_table[SITUATION_KIND].get_i32();
    if status == *FIGHTER_STATUS_KIND_ATTACK_AIR {
        if situation != *SITUATION_KIND_AIR {
            return;
        }
    }
    else if situation != *SITUATION_KIND_GROUND {
        return;
    }
    if status == *FIGHTER_STATUS_KIND_ATTACK_DASH
    && VarModule::is_flag(fighter.module_accessor, vars::yu::status::flag::ATTACK_DASH_BIG_GAMBLE)
    && VarModule::is_flag(fighter.module_accessor, vars::yu::status::flag::ATTACK_DASH_BIG_GAMBLE_TRANSITION) {
        return;
    }
    CustomCancelManager::execute_cancel(fighter);
}

/// Upstream: WuBor's `status_end_AttackAir` hook. Clears the "aerials already used in this
/// string" mask once Yu leaves his aerial chain, so the next jump starts fresh.
unsafe extern "C" fn lucina_attack_air_end(fighter: &mut L2CFighterCommon) -> L2CValue {
    if fighter.global_table[STATUS_KIND].get_i32() != *FIGHTER_STATUS_KIND_ATTACK_AIR {
        FGCModule::reset_used_aerials(fighter);
    }
    fighter.status_end_AttackAir()
}

pub fn install(agent: &mut Agent) {
    agent.status(End, *FIGHTER_STATUS_KIND_ATTACK_AIR, lucina_attack_air_end);
}
