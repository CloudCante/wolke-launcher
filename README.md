# Wolke Launcher

Rust-first Android launcher. Early prototype: one native Rust library called through JNI from a minimal Android activity. It is not yet registered as a home launcher.

## Prerequisites

- Rust 1.100.0 with the aarch64-linux-android target
- cargo-ndk 4.1.2
- Android SDK 36 and NDK 28.2.13676358
- JDK 21
- Gradle 9.5.0 (bootstrap the wrapper once)
- ADB

Set ANDROID_HOME to the SDK location and ANDROID_NDK_HOME to the NDK location. With Gradle 9.5.0 available, run from the repository root:

```sh
gradle -p android wrapper --gradle-version 9.5.0 --distribution-type all
bash build.sh
adb install -r android/build/outputs/apk/debug/wolke-debug.apk
adb shell am start -n com.cloudcante.wolke/.MainActivity
```

The screen should display "Rust is running" and "Native result: 42". This is only a JNI smoke test, not the launcher UI. One UI Home remains the default.
