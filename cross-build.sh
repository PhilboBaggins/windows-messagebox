#!/bin/sh
# Cross build application for Windows using https://github.com/cross-rs/cross

set -e  # Exit immediately if a command exits with a non-zero status
set -u  # Treat unset variables as an error and exit immediately

cd "$(dirname -- "$0")"

crossbuild()
{
    target="$1"

    echo "=== Building for $target ==="
    cross build --release --target="$target"
    echo
}

#crossbuild "i686-pc-windows-gnu"
#crossbuild "i686-pc-windows-gnullvm"
#crossbuild "i686-pc-windows-msvc"

crossbuild "x86_64-pc-windows-gnu"
#crossbuild "x86_64-pc-windows-gnullvm"
#crossbuild "x86_64-pc-windows-msvc"
