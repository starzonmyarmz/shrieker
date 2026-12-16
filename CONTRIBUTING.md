# Contributing to Shrieker

## Building

```sh
cargo xtask bundle shrieker --release     # target/bundled/Shrieker.{vst3,clap}
scripts/install.sh                        # bundle, sign ad hoc and install on macOS as X.Y.Z-dev+<sha>
scripts/clap-validator.sh target/bundled/Shrieker.clap
cargo fmt --all && cargo clippy --workspace --all-targets -- -D warnings
```

Local installs call themselves `X.Y.Z-dev+<sha>` on the panel, so you
can tell which build the host loaded. Only releases change the version.

## Tests

`cargo test` runs the engine offline: a golden render of a held note at
the default settings, plus synthetic tests for the pitch tracker,
blooming on the chosen harmonic, muting, silence, block sizes, the
feedback meter and the footswitch, and checks that every preset fits
the controls. After an intended change to the sound, rerun with
`BLESS=1` to rewrite the renders and `ui/mock.json`, and listen to them
before committing.

## Working on the UI

The editor is a webview showing `ui/index.html`, which is compiled into
the plugin. Without the plugin, the page runs against a mock, so you can
work on it in a browser:

```sh
cd ui && python3 -m http.server 8765    # open http://127.0.0.1:8765
```

Add `?version=1.2.0` to show a version other than `0.0.0`. To load
the page live in the plugin, set `SHRIEKER_UI_URL` to that URL
before starting the host.

## CI and releases

Versions follow [SemVer](https://semver.org), and the commits since the
last release decide the bump:

| Commits since the last release | Bump |
|---|---|
| a `!` or `BREAKING CHANGE:` footer | major (minor before 1.0) |
| `feat` | minor |
| `fix`, `perf`, `revert` | patch |
| anything else | no release |

`scripts/release` shows the computed bump and the changelog, then
commits, tags `vX.Y.Z` and pushes. Pass `patch`, `minor`, `major` or an
exact version to override, and `--dry-run` to only look. It refuses to
release `feat`, `fix` or `perf` commits while `[Unreleased]` in
[CHANGELOG.md](CHANGELOG.md) is empty.

- `check.yml` runs `cargo fmt --check`, clippy and the tests on PRs and
  pushes to main, and skips changes that only touch docs or packaging.
  Pushes to main also build the macOS and Windows bundles and run
  clap-validator on each.
- `changelog.yml` runs on PRs and fails when a `feat`, `fix` or `perf`
  commit doesn't touch `CHANGELOG.md`. Add the `no-changelog` label or
  put `[skip changelog]` in the subject to opt out.
- `release.yml` runs on `vX.Y.Z` tags. The tag must match `version` in
  the root `Cargo.toml`. It tests, builds a macOS bundle and a Windows
  bundle, and publishes `shrieker-X.Y.Z.zip` with `INSTALL.txt` and
  `SHA256SUMS`, using the version's changelog section as the release
  notes.
- Nothing on GitHub takes screenshots. `scripts/release` retakes
  `docs/shrieker.png` through `scripts/pre-release.sh` before the
  release commit, so the shot shows the new version. Between releases,
  retake it with `scripts/screenshot.sh` and commit it with the UI
  change it shows.
