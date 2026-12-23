#!/bin/bash
# Bismillah
# make-icons.sh - Ozden FTP v0.1
# Makes every icon of the app from its one picture, logo/ozden-ftp.png. Run it after a change of the picture, from
# anywhere. It writes src-tauri/icons and the logo of About; never edit those files by hand.
# It needs ImageMagick and the Tauri CLI.
# icon.icns and the logo of About keep the room macOS wants around the square; every other file (icon.ico of Windows, the
# PNG files of Linux) is the same picture with the square from edge to edge.
#
# Started Date: December 2026
# Webpage: https://bug7a.github.io/
#
# Copyright 2026 Bugra Ozden <bugra.ozden@gmail.com> (https://bug7a.github.io/)
# Licensed under the Apache License, Version 2.0
# SPDX-License-Identifier: Apache-2.0

set -euo pipefail
cd "$(dirname "$0")/.."
command -v cargo-tauri > /dev/null || source "$HOME/.cargo/env"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

# WHY: Windows and Linux draw an icon as large as its picture; with the room of macOS around it (a quarter of the
# width) it was smaller than the ones beside it. The square in the picture is SIDE px wide; its corners are cut again,
# as the edge of the drawing is a little rough.
SIDE=968 LEFT=142 TOP=150 CORNER=185
GROUND="#181818"
[ "$(magick identify -format %wx%h logo/ozden-ftp.png)" = 1254x1254 ] ||
    { echo "logo/ozden-ftp.png has another size: measure SIDE, LEFT, TOP and CORNER in $0 again" >&2; exit 1; }
magick logo/ozden-ftp.png -background "$GROUND" -flatten -crop "${SIDE}x$SIDE+$LEFT+$TOP" +repage \
    \( -size "${SIDE}x$SIDE" xc:black -fill white -draw "roundrectangle 0,0 $((SIDE - 1)),$((SIDE - 1)) $CORNER,$CORNER" \) \
    -alpha off -compose CopyOpacity -composite "PNG32:$WORK/full.png"

cargo tauri icon logo/ozden-ftp.png -o "$WORK/mac" > "$WORK/log.txt" 2>&1 || { cat "$WORK/log.txt" >&2; exit 1; }
cargo tauri icon "$WORK/full.png" -o "$WORK/full" > "$WORK/log.txt" 2>&1 || { cat "$WORK/log.txt" >&2; exit 1; }
cp "$WORK/mac/icon.icns" src-tauri/icons/
cp "$WORK/full/"{icon.ico,32x32.png,128x128.png,128x128@2x.png} src-tauri/icons/
cp "$WORK/mac/128x128.png" ui/images/logo.png
echo "Icons made: $(git status --short src-tauri/icons ui/images | wc -l | tr -d ' ') files differ from the last commit"
