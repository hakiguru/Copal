#!/bin/sh
# Removes Copal from the folder it was unpacked into or copied to, and what it wrote for the
# user. Presets (printers, resins, ...) stay.
#
#   sudo ./uninstall.sh [prefix]      prefix defaults to the folder this script is in
set -e
PREFIX=${1:-$(cd "$(dirname "$0")" && pwd)}
rm -f "$PREFIX/bin/copal" "$PREFIX/bin/copal-lite" "$PREFIX/bin/copal-cli"
rm -f "$PREFIX/share/applications/io.github.hakiguru.Copal.desktop" \
      "$PREFIX/share/applications/io.github.hakiguru.Copal.Lite.desktop"
rm -f "$PREFIX/share/icons/hicolor/256x256/apps/io.github.hakiguru.Copal.png" \
      "$PREFIX/share/icons/hicolor/256x256/apps/io.github.hakiguru.Copal.Lite.png" \
      "$PREFIX/share/icons/hicolor/512x512/apps/io.github.hakiguru.Copal.png"
rm -f "$PREFIX/share/mime/packages/io.github.hakiguru.Copal.xml" \
      "$PREFIX/share/metainfo/io.github.hakiguru.Copal.metainfo.xml"
rm -rf "$PREFIX/share/licenses/copal" "$PREFIX/share/licenses/copal-lite"
