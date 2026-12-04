// Minimal slice of The WuBor Patch's engine that Yu's moveset needs to run on its own.
//
// * custom_vars    - VarModule lifecycle hooks (verbatim from WuBor src/custom_vars.rs).
//                    Yu keeps his SP meter, EX flags, etc. in VarModule.
// * init_settings  - clears VarModule *status* variables on every status change
//                    (verbatim from WuBor src/system/init_settings.rs). Only touches
//                    VarModule storage, so other fighters are unaffected.
// * motion_patch   - Yu's motion_list changes, applied to Yu's slot only.
// * params         - Yu's vl.prc param changes, returned for Yu's slot only.

mod custom_vars;
mod init_settings;
mod motion_patch;
mod params;

pub fn install() {
    custom_vars::install();
    init_settings::install();
    motion_patch::install();
    params::install();
}
