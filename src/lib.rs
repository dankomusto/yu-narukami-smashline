//! Yu Narukami (P4AU) moveset over Lucina, as its own costume slot, for smashline 2.
//!
//! Ripped from The WuBor Patch by WuBoy and Bor (https://github.com/WuBoytH/The-WuBor-Patch),
//! which is licensed under the GNU AGPL v3. This port is distributed under the same license.

#![feature(simd_ffi)]
#![allow(
    unknown_lints,
    unused_macros,
    unused_must_use,
    integer_to_ptr_transmutes,
    static_mut_refs,
    non_snake_case
)]

extern crate skyline;
extern crate smash;
extern crate smash_script;
extern crate wubor_utils;
extern crate custom_var;

pub mod slots;
mod css;
mod engine;
mod yu;

#[skyline::main(name = "yu_narukami")]
pub fn main() {
    css::install();
    engine::install();
    yu::install();
}
