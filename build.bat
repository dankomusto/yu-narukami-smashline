@echo off
rem Builds the plugin and drops it into the mod folder next to this one.
cargo skyline build --release || exit /b 1
if not exist "..\Yu Narukami (Lucina c08-c11)" (
  echo Built target\aarch64-skyline-switch\release\libyu_narukami.nro
  exit /b 0
)
copy /Y "target\aarch64-skyline-switch\release\libyu_narukami.nro" "..\Yu Narukami (Lucina c08-c11)\plugin.nro"
echo Copied to "..\Yu Narukami (Lucina c08-c11)\plugin.nro"
