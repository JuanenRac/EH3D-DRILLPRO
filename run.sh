#!/usr/bin/env bash
# =============================================================================
# EH3D-DRILLPRO - run.sh
# Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
# GPL-3.0-or-later - see LICENSE
# =============================================================================
# Runs DRILLPRO. Builds it first if needed. Extra arguments are passed on:
#   ./run.sh [FILE] [--lang en|es|it|de|fr|pt|zh|ja] [--data DIR]
set -u
cd "$(dirname "$0")"
pause() { [ -n "${NOPAUSE:-}" ] || { read -r -p "Press Enter to close..." _ || true; }; }
trap pause EXIT
if [ ! -x "target/release/drillpro" ]; then
    NOPAUSE=1 ./build.sh || exit 1
fi
# The data folder of the runs is a copy of config/ made the first time: change it freely, it is not part of the repository.
data=(--data "$PWD/run-data")
for a in "$@"; do [ "$a" = "--data" ] && data=(); done
if [ "${#data[@]}" -gt 0 ]; then
    mkdir -p run-data
    for f in DRILLPRO.DCF DRILLPRO.DTD; do [ -f "run-data/$f" ] || cp "config/$f" "run-data/$f"; done
fi
"target/release/drillpro" "${data[@]}" "$@"
