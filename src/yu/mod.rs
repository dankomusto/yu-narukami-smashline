// Yu Narukami moveset, ripped from The WuBor Patch (fighters/lucina) by WuBoy and Bor.
// Licensed under the GNU AGPL v3 (see LICENSE at the repository root).
//
// Changes from upstream for this standalone port:
// * Everything is installed only for the costume slots listed in `crate::slots::YU_SLOTS`
//   (smashline 2 costume API), so every other Lucina slot stays vanilla.
// * WuBor's global engine is not shipped. The parts Yu actually depends on are re-created
//   here and in `crate::engine`, scoped to Yu's slot (see `generic.rs`).
// * WuBor-wide mechanics that are not part of Yu's kit (guard-cancel attack, airdash timing
//   tweak on directional air dodge) are left out.

#[allow(unused_imports)]
use {
    smash::{
        lua2cpp::*,
        hash40,
        phx::*,
        app::{lua_bind::*, sv_animcmd::*, *},
        lib::{lua_const::*, L2CValue}
    },
    smashline::*,
    smash_script::*,
    custom_var::*,
    custom_cancel::*,
    wubor_utils::{app::*, cancels::*, wua_bind::*, vars, table_const::*}
};

mod acmd;
mod frame;
mod status;
mod agent_init;
pub mod helper;
pub mod vl;
mod cancel;
mod generic;

mod vtable;

pub fn install() {
    let agent = &mut Agent::new("lucina");
    agent.set_costume(crate::slots::YU_SLOTS.to_vec());
    acmd::install(agent);
    frame::install(agent);
    status::install(agent);
    generic::install(agent);
    agent_init::install(agent);
    cancel::install();
    agent.install();

    vtable::install();
}
