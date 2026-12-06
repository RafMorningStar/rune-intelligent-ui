#!/usr/bin/env bash
# Build the pinned Linux x86_64 Ghostty archive when Zig's HTTP client fails behind a proxy.
set -euo pipefail

root=$(realpath -m "${1:?pass a build directory}")
mkdir -p "$root"/{archives,ghostty,zig,zig-system-stage,out}
zig="$root/zig/zig"
export ZIG_GLOBAL_CACHE_DIR="$root/zig-global"

download() {
    local url=$1 archive=$2
    if [[ ! -s "$archive" ]]; then
        curl --fail --silent --show-error --location --retry 3 --max-time 180 "$url" -o "$archive.partial"
        mv "$archive.partial" "$archive"
    fi
}

archive="$root/archives/ghostty-pinned.tar.gz"
download "https://tip.files.ghostty.org/83fb95624b0439ee660c2679b43b38c8b63769cd/libghostty-vt-source.tar.gz" "$archive"
printf '%s  %s\n' ed57ae9b95581c88f2614e976c1d3f146c02d443a3c26139200eb9de6e645eb4 "$archive" | sha256sum --check
if [[ ! -f "$root/ghostty/build.zig" ]]; then
    tar -xzf "$archive" -C "$root/ghostty" --strip-components=1
fi

archive="$root/archives/zig-pinned.tar.xz"
download "https://ziglang.org/download/0.17.0/zig-x86_64-linux-0.17.0.tar.xz" "$archive"
printf '%s  %s\n' 1cbe9df9f27e6b78d14ccbca43b6703a404ef79ef1c463de901d7f088d4e2026 "$archive" | sha256sum --check
if [[ ! -x "$zig" ]]; then
    tar -xJf "$archive" -C "$root/zig" --strip-components=1
fi

cd "$root/ghostty"
stage() {
    local url=$1 expected=$2
    local archive="$root/archives/${url##*/}.tarball.tar.gz"
    download "$url" "$archive"
    local actual
    actual=$("$zig" fetch "$archive")
    if [[ "$actual" != "$expected" ]]; then
        printf 'Package hash mismatch for %s\nExpected %s, got %s\n' "$url" "$expected" "$actual" >&2
        return 1
    fi
    local dest="$root/zig-system-stage/$expected"
    mkdir -p "$dest"
    tar -xzf "$ZIG_GLOBAL_CACHE_DIR/p/$expected.tar.gz" -C "$dest" --strip-components=2
    printf 'Verified %s\n' "$expected"
}

deps=https://deps.files.ghostty.org
stage "$deps/uucode-ea62149739404a73c202b48a33bf6dd2af4bd9b0.tar.gz" "uucode-0.2.0-ZZjBPoGFVgCiflJNFc6Io8xzC67B6PA5bUkk4LT0kCxg"
stage "$deps/translate_c-02ff0c523fb92a38939b04d0145c4a9602a74d56.tar.gz" "translate_c-2.0.0-Q_BUWltOBwBYABF84EUL208pIFeUIwbBs29FmVBaafN5"
stage "https://codeload.github.com/Vexu/arocc/tar.gz/d0c8c4d9c55daa7ef6e40cf0f630a5b5e900989b" "aro-0.0.0-JSD1QtuBNwCASyBtNF3pqTl_W3oAJQGEVyFAtrBSE_Pa"
stage "$deps/highway-66486a10623fa0d72fe91260f96c892e41aceb06.tar.gz" "N-V-__8AAGmZhABbsPJLfbqrh6JTHsXhY6qCaLAQyx25e0XE"
stage "$deps/wuffs-7411f488fe2e2c205c3d3b3d28638b7356522930.tar.gz" "N-V-__8AAP5JWgCGP_AD0teWpa4krRvE9VPZzvviGdbmN4jI"
stage "$deps/pixels-12207ff340169c7d40c570b4b6a97db614fe47e0d83b5801a932dcd44917424c8806.tar.gz" "N-V-__8AADYiAAB_80AWnH1AxXC0tql9thT-R-DYO1gBqTLc"

"$zig" build -Demit-lib-vt=true -Doptimize=ReleaseFast -Dsimd=true \
    -Dtarget=x86_64-linux-gnu -Dcpu=baseline -Dversion-string=1.4.0-main+83fb956 \
    -Dapp-runtime=none -Demit-xcframework=false -Demit-themes=false \
    --system "$root/zig-system-stage" --prefix "$root/ghostty-out"

test -s "$root/ghostty-out/lib/libghostty-vt.a"
printf '%s\n' "$root/ghostty-out/lib/libghostty-vt.a"
