#!/usr/bin/env sh
set -eu

if [ "$#" -ne 1 ]; then
    echo 'Usage: ./install.sh "/path/to/dist/MinecraftRust"' >&2
    exit 2
fi

GAME=$(cd "$1" && pwd)
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)

if [ ! -x "$GAME/mre-run" ] && [ ! -f "$GAME/mre-run" ]; then
    echo "[NexusLoad] mre-run not found in $GAME" >&2
    exit 1
fi
[ -d "$GAME/versions" ] || {
    echo "[NexusLoad] versions directory not found in $GAME" >&2
    exit 1
}

cd "$ROOT"
cargo build --release --workspace

case "$(uname -s)" in
    Linux) LOADER="target/release/libnexusload.so"; MOD="target/release/libexample_mod.so" ;;
    Darwin) LOADER="target/release/libnexusload.dylib"; MOD="target/release/libexample_mod.dylib" ;;
    *) echo "[NexusLoad] Unsupported platform: $(uname -s)" >&2; exit 1 ;;
esac
[ -f "$LOADER" ] || { echo "[NexusLoad] Missing $LOADER" >&2; exit 1; }
[ -f "$MOD" ] || { echo "[NexusLoad] Missing $MOD" >&2; exit 1; }

VERSION=""
for dir in "$GAME"/versions/*; do
    [ -d "$dir" ] || continue
    name=$(basename "$dir")
    if [ -f "$dir/$name.mcr" ]; then VERSION="$name"; fi
done
[ -n "$VERSION" ] || {
    echo "[NexusLoad] No version folder containing an equally named .mcr package." >&2
    exit 1
}

mkdir -p "$GAME/libraries" "$GAME/mods" "$GAME/versions/nexus-$VERSION"
cp "$LOADER" "$GAME/libraries/"
cp "$MOD" "$GAME/mods/"

cat > "$GAME/versions/nexus-$VERSION/nexus-$VERSION.json" <<EOF
{
  "id": "nexus-$VERSION",
  "inheritsFrom": "$VERSION",
  "loader": "libraries/$(basename "$LOADER")"
}
EOF

cat > "$GAME/start-nexus.sh.tmp" <<EOF
#!/usr/bin/env sh
cd "\$(dirname "\$0")"
exec ./mre-run "nexus-$VERSION"
EOF
mv "$GAME/start-nexus.sh.tmp" "$GAME/start-nexus.sh"
chmod +x "$GAME/start-nexus.sh"

echo "[NexusLoad] Installed for MRE $VERSION."
echo "Launch: $GAME/start-nexus.sh"
