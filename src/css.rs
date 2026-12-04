//! Gives Yu his own character-select icon instead of being Lucina's extra colours.
//!
//! The CSK Collection redirects the new `ui_chara_yu` entry to Lucina's costume slots
//! starting at `YU_SLOTS[0]` (c08), so picking Yu's colours 1-4 loads Lucina c08-c11.
//! His UI files are named after him: `chara_N_yu_00` .. `chara_N_yu_03`.

use std::collections::HashMap;
use the_csk_collection_api::*;

use crate::slots::YU_SLOTS;

const UI_CHARA_YU: u64 = 0xbf8849a2d; // hash40("ui_chara_yu")
const UI_CHARA_LUCINA: u64 = 0xf93549e35; // hash40("ui_chara_lucina")
const COLOR_START_INDEX: u64 = 0x11895f00fc; // hash40("color_start_index")
const ORIGINAL_UI_CHARA_HASH: u64 = 0x160ab9eb98; // hash40("original_ui_chara_hash")

// hash40("ui_chara_yu_0N") / hash40("ui_chara_lucina_0N")
const YU_LAYOUTS: [u64; 4] = [0xe30d04622, 0xe47d776b4, 0xedede270e, 0xea9d91798];
const LUCINA_LAYOUTS: [u64; 4] = [0x12c05aa351, 0x12b75d93c7, 0x122e54c27d, 0x125953f2eb];

/// Position on the select screen. 50 is Byleth's spot in the user's series-ordered CSS;
/// plugin entries come after the file's entries on a tie, so Yu lands right after Byleth.
const DISP_ORDER: i8 = 50;

pub fn install() {
    add_chara_db_entry_info(CharacterDatabaseEntry {
        ui_chara_id: UI_CHARA_YU,
        clone_from_ui_chara_id: Some(UI_CHARA_LUCINA),
        name_id: StringType::Overwrite(CStrCSK::new("yu")),
        disp_order: SignedByteType::Overwrite(DISP_ORDER),
        save_no: SignedByteType::Overwrite(-1),
        is_dlc: BoolType::Overwrite(false),
        is_patch: BoolType::Overwrite(false),
        color_num: UnsignedByteType::Overwrite(YU_SLOTS.len() as u8),
        extra_index_maps: UnsignedByteMap::Overwrite(HashMap::from([(
            COLOR_START_INDEX,
            UnsignedByteType::Overwrite(YU_SLOTS[0] as u8),
        )])),
        extra_hash_maps: Hash40Map::Overwrite(HashMap::from([(
            ORIGINAL_UI_CHARA_HASH,
            Hash40Type::Overwrite(UI_CHARA_LUCINA),
        )])),
        ..Default::default()
    });

    for (yu, lucina) in YU_LAYOUTS.iter().zip(LUCINA_LAYOUTS.iter()) {
        add_chara_layout_db_entry_info(CharacterLayoutDatabaseEntry {
            ui_layout_id: *yu,
            clone_from_ui_layout_id: Some(*lucina),
            ui_chara_id: Hash40Type::Overwrite(UI_CHARA_YU),
            ..Default::default()
        });
    }
}
