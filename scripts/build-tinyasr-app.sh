#!/bin/bash
# Build the opt-in GPL variant using Hex's macOS bundle builder.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
usage() {
    printf 'Usage: %s [--local]\n' "${0##*/}" >&2
    exit 2
}
case "$#" in
    0)
        export HEX_TEST_BUILD=1 HEX_RELEASE_UNSIGNED=0 HEX_LOCAL_BUILD=0
        bundle="$root/target/app/Hex Test.app"
        ;;
    1)
        [ "$1" = --local ] || usage
        export HEX_TEST_BUILD=0 HEX_RELEASE_UNSIGNED=1 HEX_LOCAL_BUILD=1
        bundle="$root/target/app/Hex.app"
        ;;
    *) usage ;;
esac

export HEX_REAL_CARGO
HEX_REAL_CARGO=$(command -v cargo)
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-2}

shim=$(mktemp -d "${TMPDIR:-/tmp}/hex-tinyasr-cargo.XXXXXX")
trap 'unlink "$shim/cargo"; rmdir "$shim"' EXIT
cat > "$shim/cargo" <<'SHIM'
#!/bin/sh
if [ "$1" = build ]; then
    shift
    exec "$HEX_REAL_CARGO" build --features tinyasr "$@"
fi
exec "$HEX_REAL_CARGO" "$@"
SHIM
chmod +x "$shim/cargo"

PATH="$shim:$PATH" bash "$root/scripts/build-app.sh"
# Include the upstream GPL text in the app's license resources, then sign the
# resource change with the same ad-hoc identity as the bundle builder.
cp "$root/vendor/tinyasr/LICENSE" "$bundle/Contents/Resources/TinyASR-LICENSE"
codesign --force --sign - --preserve-metadata=entitlements "$bundle"
codesign --verify --deep --strict "$bundle"
