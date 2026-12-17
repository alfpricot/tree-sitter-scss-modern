# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## 0.4.1 (2026-12-17)

### Bug Fixes

* **release:** hold the registry publishes when the Python build is cancelled (#69)

## 0.4.0 (2026-12-11)

### Features

* add Python and Go bindings (#60)

### Bug Fixes

* **ci:** drop matrix expressions from job names (#63)

## 0.3.3 (2026-12-09)

### Bug Fixes

* **grammar:** parse unquoted url paths, empty params, and space-separated lists (#56) (#55)

## 0.3.2 (2026-12-08)

### Bug Fixes

* **grammar:** parse escaped names and multi-line interpolation in strings (#53) (#52)

## 0.3.1 (2026-12-08)

### Bug Fixes

* **grammar:** parse backslash line continuations in strings again (#50) (#49)

## 0.3.0 (2026-12-08)

### Features

* **grammar:** update the CSS base grammar to tree-sitter-css 0.25.0 (#47) (#46)

### Bug Fixes

* **deps:** accept any cc 1.x release from 1.10 on (#45) (#44)

## 0.2.0 (2026-11-14)

### Features

* **grammar:** accept legacy elseif, add a scope node, and complete the highlights query (#37)

### Bug Fixes

* **scanner:** skip strings and comments in colon lookahead and accept non-ASCII names (#36)
* **grammar:** parse unary signs, modulo, and hyphenated module namespaces (#35)

## 0.1.1 (2026-10-29)

### Bug Fixes

* **scanner:** recognize a pseudo-class block after an interpolation (#28)

## [Unreleased]

## [0.1.0](https://github.com/meloncholera/tree-sitter-scss-modern/releases/tag/v0.1.0) - 2026-10-04

### Added

- accept flags in configuration maps and a spread in content ([#9](https://github.com/meloncholera/tree-sitter-scss-modern/pull/9))
- parse container queries, range media queries, and nested properties ([#8](https://github.com/meloncholera/tree-sitter-scss-modern/pull/8))
- parse boolean operators, @for to, and mixin spread and using ([#7](https://github.com/meloncholera/tree-sitter-scss-modern/pull/7))
- parse the module system, variable flags, and maps ([#6](https://github.com/meloncholera/tree-sitter-scss-modern/pull/6))
- initial SCSS grammar fork
- Initial commit

### Other

- *(deps)* update eslint and node-gyp ([#10](https://github.com/meloncholera/tree-sitter-scss-modern/pull/10))
- fix verify order and add parse-rate measurement ([#5](https://github.com/meloncholera/tree-sitter-scss-modern/pull/5))
- bump actions/upload-artifact from 6 to 7
- bump actions/upload-artifact from 4 to 6
- bump actions/setup-node from 5 to 6
- bump actions/checkout from 5 to 6
- bump tree-sitter/parser-test-action from 2 to 3
- bump actions/setup-node from 4 to 5
- bump actions/checkout from 4 to 5
- *(deps-dev)* bump tar-fs from 2.1.1 to 2.1.3
- bump tree-sitter/setup-action from 1 to 2
- add license file
- *(rust)* use platform dependant build flags
- fix ci badge
