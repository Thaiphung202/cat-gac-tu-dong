name: Build Desktop Installers (Windows .exe + macOS .dmg)

on:
  workflow_dispatch:
  push:
    tags:
      - 'v*'

jobs:
  build-windows:
    runs-on: windows-latest
    steps:
      - uses: actions/checkout@v4
      - uses: actions/setup-node@v4
        with:
          node-version: 20
      - uses: dtolnay/rust-toolchain@stable
      - run: npm install
      - run: npx tauri build --bundles nsis
      - uses: actions/upload-artifact@v4
        with:
          name: CatGacTuDong-Windows-Setup-EXE
          path: src-tauri/target/release/bundle/nsis/*.exe

  build-macos:
    runs-on: macos-latest
    steps:
      - uses: actions/checkout@v4
      - uses: actions/setup-node@v4
        with:
          node-version: 20
      - uses: dtolnay/rust-toolchain@stable
      - run: rustup target add aarch64-apple-darwin x86_64-apple-darwin
      - run: npm install
      - run: npx tauri build --bundles dmg --target universal-apple-darwin
      - uses: actions/upload-artifact@v4
        with:
          name: CatGacTuDong-macOS-DMG
          path: src-tauri/target/universal-apple-darwin/release/bundle/dmg/*.dmg
