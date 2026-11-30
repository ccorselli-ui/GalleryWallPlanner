#!/bin/sh
# Builds Picture Wall Planner as a macOS app:
#  1. the website pages and the planner engine (../build.sh -> ../dist)
#  2. the Tauri app that shows them in a native window (cargo, release)
#  3. the .app bundle with its icon, signed for this Mac, and a .dmg to share
set -e
cd "$(dirname "$0")"
HERE="$PWD"

sh ../build.sh

CARGO=cargo
for c in ../.toolchain/rustup/toolchains/*/bin/cargo; do
  if [ -x "$c" ]; then
    CARGO="$(cd "$(dirname "$c")" && pwd)/cargo"
    RUSTC="$(dirname "$CARGO")/rustc"
    RUSTUP_HOME="$(cd ../.toolchain/rustup && pwd)"
    CARGO_HOME="$(cd ../.toolchain/cargo && pwd)"
    export RUSTC RUSTUP_HOME CARGO_HOME
    break
  fi
done

"$CARGO" build --release

NAME="Picture Wall Planner"
OUT="$HERE/out"
APP="$OUT/$NAME.app"
mkdir -p "$OUT"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp target/release/picture-wall-planner "$APP/Contents/MacOS/picture-wall-planner"
strip -x "$APP/Contents/MacOS/picture-wall-planner" 2>/dev/null || true

# app icon: every size macOS asks for, from the 1024 px picture
SET="$OUT/icon.iconset"
rm -rf "$SET"
mkdir -p "$SET"
for s in 16 32 128 256 512; do
  sips -z $s $s icons/icon.png --out "$SET/icon_${s}x${s}.png" >/dev/null
  d=$((s * 2))
  sips -z $d $d icons/icon.png --out "$SET/icon_${s}x${s}@2x.png" >/dev/null
done
iconutil -c icns "$SET" -o "$APP/Contents/Resources/icon.icns"
rm -rf "$SET"

cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>$NAME</string>
  <key>CFBundleDisplayName</key><string>$NAME</string>
  <key>CFBundleIdentifier</key><string>app.picturewallplanner.desktop</string>
  <key>CFBundleVersion</key><string>1.0.0</string>
  <key>CFBundleShortVersionString</key><string>1.0.0</string>
  <key>CFBundleExecutable</key><string>picture-wall-planner</string>
  <key>CFBundleIconFile</key><string>icon</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>LSApplicationCategoryType</key><string>public.app-category.graphics-design</string>
</dict>
</plist>
PLIST

# sign for this Mac (no Apple developer account needed to run it here)
codesign --force --deep --sign - "$APP"

# a disk image to copy or share
DMG="$OUT/Picture-Wall-Planner.dmg"
rm -f "$DMG"
STAGE="$OUT/dmg"
rm -rf "$STAGE"
mkdir -p "$STAGE"
cp -R "$APP" "$STAGE/"
ln -s /Applications "$STAGE/Applications"
hdiutil create -quiet -volname "$NAME" -srcfolder "$STAGE" -ov -format UDZO "$DMG"
rm -rf "$STAGE"

echo "built $APP"
echo "built $DMG"
