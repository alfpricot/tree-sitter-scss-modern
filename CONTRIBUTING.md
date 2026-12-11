# Contributing to tree-sitter-scss-modern

A tree-sitter grammar for current SCSS syntax, with Rust, Node.js, Python, and Go bindings.

## Before you start

1. Branch from **`dev`**. `main` is the production branch; a promotion pull request from `dev` into it cuts the release.
2. Read [ARCHITECTURE.md](ARCHITECTURE.md) for what each directory holds.

## Local setup

```sh
npm ci --ignore-scripts
npm rebuild tree-sitter-cli
npx --no-install tree-sitter generate
cargo build
```

You need Node.js 24 or newer (CI and `.nvmrc` use 26) and Rust 1.90 or newer. The crate builds with 1.85, its declared `rust-version`, but `cargo test` and `cargo clippy --all-targets` also build the `tree-sitter` dev-dependency, which needs 1.90. Go 1.26 or newer (with cgo, so a C compiler) and Python 3.11 or newer are needed only when you touch the Go binding, the Python binding, or the parser they build from.

The exact tree-sitter CLI version is declared in `package.json` and resolved by `package-lock.json`; CI uses the same lockfile. `--ignore-scripts` skips the CLI's binary download, so `npm rebuild tree-sitter-cli` fetches it.

The generated parser (`src/parser.c`, `src/grammar.json`, and `src/node-types.json`) is committed. Regenerate it and commit the diff after every `grammar.js` change. On Windows without MSVC, set `CC` and `CXX` to an installed GCC-compatible toolchain (for example `CC=gcc CXX=g++`).

## Validation before a pull request

The `Verify` workflow runs these checks:

```sh
npx --no-install tree-sitter generate
node test/generate-node-kinds.mjs
npm run lint
npm run format:check
node --test tools/*.test.mjs
npx --no-install tree-sitter test
npx --no-install tree-sitter parse examples/*.scss
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
npm test
go test ./bindings/go
```

For the Python binding, in a virtual environment:

```sh
pip install . pytest "tree-sitter~=0.25"
pytest bindings/python/tests
```

- The workflow fails when `tree-sitter generate` or `node test/generate-node-kinds.mjs` leaves a diff, so commit `src/parser.c`, `src/grammar.json`, `src/node-types.json`, and `test/node-kinds.txt` with the grammar change.
- `test/corpus/` holds the tree assertions, including the SCSS constructs from the original probe list. Add a corpus test for every grammar change.
- Every file in `examples/` must parse with no `ERROR`, `MISSING`, or zero-width node.
- `npm run lint` also type-checks `tools/` and `bindings/node/` with `tsc`. `npm test` needs a full `npm ci` so the native addon is built.
- `npm run format` applies formatting; the generated parser under `src/` is excluded.
- CI also compiles `src/scanner.c` with `-Wall -Wextra -Wpedantic -Werror`. When a path the crate builds from changes, it builds the crate with Rust 1.85, its declared `rust-version`.
- When the scanner or `verify.yml` changes, CI fuzzes the parser with `npx --no-install tree-sitter fuzz`. The command exits 0 even when a case fails, so read its summary for `failed fuzzing`.
- CI runs the version, package-contents, and prebuild checks through the shared actions in [alfpricot/tree-sitter-tools](https://github.com/alfpricot/tree-sitter-tools). The copies in `tools/` are only for local checks (`node tools/release-policy.mjs versions` and `node tools/package-check.mjs`) and for release re-runs of tags cut before the move to those actions.
- `node test/parse-rate.mjs <directory>` lists the `.scss` files under a directory whose tree contains an `ERROR`, `MISSING`, or zero-width node, which is useful for checking a change against a larger body of stylesheets.

CI also validates the pull request title, scans for secrets, and lints the workflow and YAML files.

## Pull requests

- Open pull requests against **`dev`**.
- Use a Conventional Commit title (`feat:`, `fix:`, `docs:`, `chore:`, `test:`, ...).
- Keep each pull request to one change, and link the issue it resolves in the body.
- gala computes versions and `CHANGELOG.md` from commit messages when a promotion reaches `main`, so do not edit either by hand.

## Copied files

Some files are shared with the other `alfpricot/tree-sitter-*` grammar repositories and differ between them only in the grammar name. Each starts with a header naming the reference copy in [`tree-sitter-snowflake`](https://github.com/alfpricot/tree-sitter-snowflake): `.github/dependabot.yml`, `.oxfmtrc.json`, `.oxlintrc.json`, `.rustfmt.toml`. When you fix one of them, carry the same fix to the reference copy and the other grammar repositories, or say in the pull request why it does not apply there.

The workflows in `.github/workflows/`, the binding scaffolding under `bindings/`, `pyproject.toml`, and `setup.py` follow the same layout in every grammar without being identical, so a fix to a part they share is ported the same way. The release, package-content, version, and CI-plan checks are not copied: Verify and Release run them from the shared actions in [`alfpricot/tree-sitter-tools`](https://github.com/alfpricot/tree-sitter-tools), pinned at `@v1`, so a fix to those goes there.

## Releases

Releases are cut by gala from the Conventional Commit history when `dev` is promoted to `main`; do not bump versions or edit `CHANGELOG.md` by hand. The version lives in `Cargo.toml`, `package.json`, `tree-sitter.json`, and `pyproject.toml`, and a release bumps all of them and regenerates the parser in the release commit. Publishing needs this repository setup, which must be in place before the next promotion to `main`:

- Two environments, `release` and `publish`.
- The `RELEASE_DEPLOY_KEY` secret in the `release` environment (not at repository level), with a matching write deploy key that is a bypass actor on the `main` and `dev` rulesets and the `v*` tag ruleset. The `Gala release` workflow runs in that environment and passes the key only to the step that runs gala.
- A trusted publisher on crates.io for `tree-sitter-scss-modern` and on npm for `tree-sitter-scss-modern`, each naming this repository, the workflow file `release.yml`, and the environment `publish`. The `Release` workflow exchanges the job's OIDC token for short-lived publish credentials, so the current workflow uses no `CARGO_REGISTRY_TOKEN` or `NPM_TOKEN` secret. Neither secret is set. The `release.yml` of every tag up to v0.3.3 reads both, so add them back before re-running one of those releases. GitHub Packages uses the workflow's own token.
- A pending trusted publisher on PyPI for `tree-sitter-scss-modern`, naming this repository, the workflow `release.yml`, and the environment `publish` (PyPI accepts a pending publisher for a project that does not exist yet), then the repository variable `PUBLISH_PYPI` set to `true`. Until it is `true`, a release builds the wheels and sdist but publishes nothing to PyPI.
- Go needs no setup: the module is read from the release tags.
