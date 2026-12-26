#!/usr/bin/env bash
# Mandy Voice for PengVIn (Linux): rebuilds the story archives with Mandy's voice and installs the
# PengVIn mod that shows them to the game in place of its own. Nothing in the game folder is written.
#
#   ./install-pengvin.sh              build, rebuild the archives if needed, install, switch on
#   ./install-pengvin.sh --repack     rebuild the archives even if they look current
#   ./install-pengvin.sh --no-enable  as the first, but switch it on yourself (Launcher, Mods)
#   ./install-pengvin.sh --uninstall  remove the mod and its rebuilt archives
#
# Needs: cargo, wine (runs tools/vicerpf/vicerpf.exe), about 21 GB free where PengVIn's mods
# folder is (the rebuilt archives live in its data folder).
# Where things are (each can be set):
#   PENGVIN_SRC   a PengVIn source tree. Default: ../PengVIn beside this folder, else the one
#                 PengVIn installed (~/.local/share/PengVIn/current/source).
#   PENGVIN_MODS  PengVIn's mods folder. Default: [title] mods in ~/.config/PengVIn/config.toml,
#                 else ~/.local/share/PengVIn/mods.
#   GAME          the game folder. Default: game = in ~/.config/PengVIn/config.toml.
# Close the game first.
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
enable=1 repack=0 uninstall=0
for arg in "$@"; do
    case "$arg" in
        --no-enable) enable=0 ;;
        --repack) repack=1 ;;
        --uninstall) uninstall=1 ;;
        -h|--help) sed -n '2,19p' "$0"; exit 0 ;;
        *) echo "unknown option: $arg" >&2; exit 2 ;;
    esac
done

data_home="${XDG_DATA_HOME:-$HOME/.local/share}"
config_home="${XDG_CONFIG_HOME:-$HOME/.config}"
cache_home="${XDG_CACHE_HOME:-$HOME/.cache}"
config="$config_home/PengVIn/config.toml"
id="mandy-voice"

# A value from PengVIn's config: $1 the section ("" for the top), $2 the key.
config_value() {
    [[ -f "$config" ]] || return 0
    awk -v want="$1" -v key="$2" '
        /^[[:space:]]*\[/ { section = $0; gsub(/[[:space:]\[\]]/, "", section); next }
        section == want && $0 ~ "^[[:space:]]*" key "[[:space:]]*=" {
            sub(/^[^=]*=[[:space:]]*/, ""); sub(/[[:space:]]*(#.*)?$/, ""); gsub(/^"|"$/, ""); print; exit
        }' "$config"
}

# The mods folder.
mods="${PENGVIN_MODS:-$(config_value title mods)}"
mods="${mods:-$data_home/PengVIn/mods}"
mods="${mods/#\~/$HOME}"
dest="$mods/$id"
data="$mods/.pengvin/data/$id"
state="$mods/.pengvin/state.toml"
echo "PengVIn mods folder: $mods"

if [[ "$uninstall" == 1 ]]; then
    rm -rf "$dest" "$data/rpf" "$data/stage"
    [[ -f "$state" ]] && sed -i -E "/^[[:space:]]*\"?$id\"?[[:space:]]*=/d" "$state"
    echo "removed $dest and the rebuilt archives in $data"
    exit 0
fi

# 1. PengVIn's source, for its mod interface (crates/pengvin-mod).
src="${PENGVIN_SRC:-}"
if [[ -z "$src" ]]; then
    for candidate in "$here/../PengVIn" "$here/../PengVin" "$data_home/PengVIn/current/source"; do
        if [[ -f "$candidate/crates/pengvin-mod/Cargo.toml" ]]; then src="$candidate"; break; fi
    done
fi
if [[ -z "$src" || ! -f "$src/crates/pengvin-mod/Cargo.toml" ]]; then
    echo "No PengVIn source tree found (it needs crates/pengvin-mod). Set PENGVIN_SRC=/path/to/PengVIn." >&2
    exit 1
fi
src="$(cd "$src" && pwd)"
ln -sfn "$src" "$here/.pengvin-src"
echo "PengVIn source: $src"

# 2. Build the mod.
cargo build --release --manifest-path "$here/pengvin/Cargo.toml"
lib="$here/pengvin/target/release/libmandy_voice.so"
[[ -f "$lib" ]] || { echo "the build made no $lib" >&2; exit 1; }

# 3. The game, read only.
game="${GAME:-$(config_value "" game)}"
game="${game/#\~/$HOME}"
exe="$game/game_scarlett_master.exe"
[[ -f "$exe" && -f "$game/pack/story000/story000.rpf" ]] || {
    echo "No game at '$game' (needs game_scarlett_master.exe and pack/story000/story000.rpf). Set GAME=/path." >&2
    exit 1
}
echo "game: $game"

# 4. The rebuilt archives, in the mod's data folder: rpf/pack/story000/story000.rpf and
# rpf/pack/story000_restofworld/story000_restofworld.rpf. Rebuilt when the voice files or the
# game changed (a stamp records both), or with --repack.
stamp_now="$(sha256sum "$here/checksums.sha256" | cut -c1-64) $(stat -c %s "$exe") $(stat -c %s "$game/pack/story000/story000.rpf")"
if [[ "$repack" == 0 && -f "$data/rpf/.built-from" && "$(cat "$data/rpf/.built-from")" == "$stamp_now" ]]; then
    echo "rebuilt archives are current: $data/rpf"
else
    command -v wine >/dev/null || { echo "wine is needed to run tools/vicerpf/vicerpf.exe" >&2; exit 1; }
    mkdir -p "$data"
    need=$((21 * 1024 * 1024))   # KB
    free=$(df -Pk "$data" | awk 'NR == 2 { print $4 }')
    if (( free < need )); then
        echo "Not enough room: $((free / 1024 / 1024)) GB free in $data, about 21 GB needed." >&2
        echo "Move PengVIn's mods folder to a bigger drive ([title] mods in $config) and run this again." >&2
        exit 1
    fi
    export WINEPREFIX="${MANDY_WINEPREFIX:-$cache_home/mandy-voice/wine}" WINEDEBUG=-all
    mkdir -p "$WINEPREFIX"
    vicerpf=(wine "$here/tools/vicerpf/vicerpf.exe" --exe "Z:$exe")
    echo "checking the voice files against the game..."
    "${vicerpf[@]}" mod check "Z:$game" "Z:$here/audio"
    rm -rf "$data/stage"
    mkdir -p "$data/stage"
    echo "rebuilding the story archives (about 20 GB; this takes a while)..."
    "${vicerpf[@]}" mod pack "Z:$game" "Z:$here/audio" -o "Z:$data/stage" 2>&1 | tee "$data/pack.log"
    if grep -q "is left out" "$data/pack.log"; then
        echo "vicerpf left voice files out (see $data/pack.log); nothing installed." >&2
        exit 1
    fi
    while IFS= read -r -d '' built; do
        echo "verifying ${built#"$data/stage/"}..."
        "${vicerpf[@]}" verify "Z:$built"
    done < <(find "$data/stage" -type f -name '*.rpf' -print0)
    [[ -f "$data/stage/pack/story000/story000.rpf" ]] || { echo "vicerpf wrote no story000.rpf" >&2; exit 1; }
    rm -rf "$data/rpf"
    mv "$data/stage" "$data/rpf"
    printf '%s' "$stamp_now" > "$data/rpf/.built-from"
    echo "rebuilt archives: $data/rpf"
fi

# 5. The package: mods/mandy-voice/{mod.toml, libmandy_voice.so, README.md}, put in place whole.
tmp="$mods/.$id.new"
rm -rf "$tmp"
mkdir -p "$tmp"
install -m 0644 "$here/pengvin/mod.toml" "$tmp/mod.toml"
install -m 0755 "$lib" "$tmp/libmandy_voice.so"
install -m 0644 "$here/pengvin/README.md" "$tmp/README.md"
rm -rf "$dest"
mv "$tmp" "$dest"
echo "installed: $dest"

# 6. Switched on in PengVIn's own list.
if [[ "$enable" == 1 ]]; then
    mkdir -p "$mods/.pengvin"
    touch "$state"
    if grep -qE "^[[:space:]]*\"?$id\"?[[:space:]]*=" "$state"; then
        sed -i -E "s/^([[:space:]]*\"?$id\"?[[:space:]]*=).*/\1 true/" "$state"
    elif grep -qE '^[[:space:]]*\[enabled\][[:space:]]*$' "$state"; then
        sed -i -E "0,/^[[:space:]]*\[enabled\][[:space:]]*\$/s//[enabled]\n$id = true/" "$state"
    else
        printf '\n[enabled]\n%s = true\n' "$id" >> "$state"
    fi
    echo "switched on in $state"
else
    echo "switch it on in the PengVIn Launcher: Mods, Mandy Voice."
fi

echo
echo "Start the game from PengVIn as usual. Log: $data/mandy-voice.log"
