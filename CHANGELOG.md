# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.6.9](https://github.com/0hirume/breathers/compare/v0.6.8...v0.6.9) - 2026-12-27

### Added

- **astro:** format frontmatter and scripts

### Other

- **deps:** update dependencies and simplify lints

## [0.6.8](https://github.com/0hirume/breathers/compare/v0.6.7...v0.6.8) - 2026-12-14

### Other

- **deps:** update vermis to 0.10
- **discovery:** reuse directory entry file types
- **discovery:** inherit parent settings for directories without a project file
- **rust:** classify each statement once per container
- **rust:** split container and separate out of breathe
- **command:** model the report mode as an enum
- **configuration:** destructure the project in overlay
- **powershell:** order member beside container
- **syntax:** drop the unused protected parameter from breathe

## [0.6.7](https://github.com/0hirume/breathers/compare/v0.6.6...v0.6.7) - 2026-11-23

### Other

- **release:** version chore commits
- **deps:** update vermis to 0.9

## [0.6.6](https://github.com/0hirume/breathers/compare/v0.6.5...v0.6.6) - 2026-11-13

### Added

- **luau:** separate multiline table entries

### Other

- **deps:** update cargo-dist to 0.34.0
- simplify Breathers configuration
- **deps:** update vermis to 0.8

## [0.6.5](https://github.com/0hirume/breathers/compare/v0.6.4...v0.6.5) - 2026-10-24

### Fixed

- **ci:** deploy schema when Pages workflow changes

### Other

- separate multiline parser imports
- **release:** publish schema to GitHub Pages
- shorten README

## [0.6.4](https://github.com/0hirume/breathers/compare/v0.6.3...v0.6.4) - 2026-10-24

### Added

- add Git-aware selection and fixture-tested formatting

### Other

- stop ignoring local mise configuration
- **release:** align release-plz with instar
- **ci:** update pinned workflow actions
- align check and release tooling
## [0.6.3](https://github.com/0hirume/breathers/compare/v0.6.2...v0.6.3) - 2026-10-17

### Fixed

- use formatter-friendly spacing and discovery defaults

### Other


#### Release

- streamline notes and published assets

## [0.6.2](https://github.com/0hirume/breathers/compare/v0.6.1...v0.6.2) - 2026-10-15

### Fixed

- *(rust)* space multiline extern declarations

## [0.6.1](https://github.com/0hirume/breathers/compare/v0.6.0...v0.6.1) - 2026-10-11

### Fixed

- *(ci)* separate version jobs and preserve queued releases

### Other

- run full checks only on pull requests

## [0.6.0](https://github.com/0hirume/breathers/compare/v0.5.9...v0.6.0) - 2026-10-11

### Added

- [**breaking**] format C and C++ with Tree-sitter
- [**breaking**] remove language server support
- add ergonomic CLI modes and short aliases

### Fixed

- preserve LF checkout for test fixtures
- *(ci)* match Mise installer tool identities

### Other

- normalize repository text files to LF
- automate versioning and binary releases
- streamline platform checks with Nushell
- share statement unwrapping
- simplify README wording
- parallelize batch formatting with Rayon
- tighten Rust and Clippy lints
- update dependencies and enable default features
- extract multiline examples into frozen fixtures
- consolidate formatter traversal and test ownership
