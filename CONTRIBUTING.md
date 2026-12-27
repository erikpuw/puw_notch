# Contributing to PUW Notch

Bug reports, translation fixes and small pull requests are welcome. New here? Look for issues labelled [good first issue](https://github.com/erikpuw/puw_notch/labels/good%20first%20issue).

Please open an issue before you start on a new feature or a change to how the notch looks. PUW Notch is kept small on purpose, and some ideas will be turned down.

For a security problem, follow [SECURITY.md](SECURITY.md) and do not open a public issue.

## Build

PUW Notch only builds on Windows. You need:

- [Rust](https://rustup.rs) stable with the MSVC toolchain (`x86_64-pc-windows-msvc`)
- Visual Studio Build Tools with the "Desktop development with C++" workload

```powershell
git clone https://github.com/erikpuw/puw_notch.git
cd puw_notch
cargo build --release
target\release\puw_notch.exe
```

Quit any running copy from the tray icon first. Windows cannot replace an exe that is in use.

To build the installer into `dist\`:

```powershell
powershell -ExecutionPolicy Bypass -File tools/build-dist.ps1
```

## Test

Run these before you open a pull request:

```powershell
cargo test --workspace --locked
powershell -NoProfile -ExecutionPolicy Bypass -File tools/puw-notch-approve.tests.ps1
```

`--workspace` matters: plain `cargo test` skips the installer's tests.

Some tests are marked `#[ignore]` because they need the network, a running music player or a person looking at the result. Run one by name:

```powershell
cargo test banner_preview -- --ignored
```

Tests with `preview` in the name draw part of the app and save a `.bmp` file, most of them in `target\`. They are a quick way to check a visual change.

GitHub Actions runs the tests and builds the installer for every pull request.

## Code

- Add a test when you fix a bug or change behaviour. Tests sit at the bottom of the file they cover.
- Do not add `//` comments to the Rust code. Put the meaning in names and tests.
- Text shown to the user goes through `tr("Vietnamese", "English")`. Add the Chinese, Japanese, Korean and Thai versions to `src/i18n/words.rs`. A test fails if one is missing, so say in the pull request if you need help with a language.
- An open page is drawn once and then left alone until its content changes. A looping animation gets its own layer, so the notch stays near 0% CPU at rest.
- Remove code that your change leaves unused.

## Pull requests

1. Fork the repository and branch from `main`.
2. Keep each pull request to one change.
3. Write commit messages like the existing ones, for example `fix(weather): show wind in mph with °F`.
4. Say what changed and how you tested it. Add before and after pictures for a visual change.
5. Leave the version number alone. It is raised at release time.

Contributions are released under the [MIT License](LICENSE).
