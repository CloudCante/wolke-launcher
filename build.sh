#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")"

if [[ ! -f android/gradlew ]]; then
    echo "Generate the Gradle 9.5.0 wrapper first (see README.md)." >&2
    exit 1
fi

cargo ndk -t arm64-v8a --platform 28 -o android/src/main/jniLibs build
cd android
bash ./gradlew assembleDebug
