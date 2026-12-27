#!/bin/sh
set -e
GAME=$(cd "$1" && pwd)
cd "$(dirname "$0")"
${CARGO:-cargo} build --release
V=""
for d in "$GAME"/versions/*; do [ -f "$d/$(basename "$d").mcr" ] && V=$(basename "$d"); done
[ -n "$V" ] || { echo "сначала соберите игру"; exit 1; }
mkdir -p "$GAME/libraries" "$GAME/mods" "$GAME/versions/nexus-$V"
cp target/release/libnexusload.so "$GAME/libraries/"
cp target/release/libexample_mod.so "$GAME/mods/"
echo "{\"id\":\"nexus-$V\",\"inheritsFrom\":\"$V\",\"loader\":\"libraries/libnexusload.so\"}" > "$GAME/versions/nexus-$V/nexus-$V.json"
printf '#!/bin/sh\nexec "$(dirname "$0")/mre-run" nexus-%s\n' "$V" > "$GAME/start-nexus.sh"
chmod +x "$GAME/start-nexus.sh"
