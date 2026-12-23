# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [2.0.1](https://github.com/DenisGorbachev/fjall-cli/compare/v2.0.0...v2.0.1) - 2026-12-23

### Fixed

- *(deps)* replace tempdir with tempfile to fix security advisory
- Cargo

## [2.0.0](https://github.com/DenisGorbachev/fjall-cli/compare/v1.0.1...v2.0.0) - 2026-11-16

### Fixed

- tolerate Clippy derive macro regression
- validate generated files before commits
- CLAUDE
- Cargo
- shuck
- install-hooks
- AGENTS
- CargoMetadata
- update errgonomic
- update errgonomic
- update errgonomic
- support
- README
- refactor to support workspaces
- update errgonomic
- update errgonomic
- clippy
- clippy
- general
- Cargo
- absolute_paths
- Cargo
- bump Rust version
- AGENTS
- AGENTS
- clippy::arithmetic_side_effects
- AGENTS
- fnox
- mv yolobox .yolobox
- configure deno not to put modules under node_modules
- idiomatic_version_file_enable_tools
- update errgonomic
- update errgonomic
- update errgonomic
- update errgonomic
- update errgonomic
- update errgonomic
- update errgonomic
- update errgonomic
- update errgonomic
- remove ignores for cargo-machete

### Other

- deny Cargo warnings
- remove redundant homepages and disable age gate
- manage generated Markdown with Nushell
- separate CI tests and validate Nushell
- refresh errgonomic documentation
- *(deps)* update errgonomic to 0.5.3
- update errgonomic

## [1.0.1](https://github.com/DenisGorbachev/fjall-cli/compare/v1.0.0...v1.0.1) - 2026-02-16

### Fixed

- clear_bug_repro
- README

## [1.0.0](https://github.com/DenisGorbachev/fjall-cli/releases/tag/v1.0.0) - 2026-02-15

### Added

- implement AGENTS script
- error-handling
- use rumdl
- repomix
- production-ready
- allow more commands
- cargo-expand
- update edition
- update Claude settings
- add .repomixignore
- fix commitlint
- add strum
- normalize url in README
- add fix:deps
- add CLAUDE.md
- switch to .repoconf
- add setup-managed-files
- add --all-features to mise.toml
- add files
- add files

### Fixed

- Cargo
- README
- general
- AGENTS
- serde
- update errgonomic
- update errgonomic
- includeCargoDependencyFileIfExists
- don't include all agent docs
- AGENTS
- AGENTS
- auto-resolve the docs
- ExitCode cli guidance
- add itertools
- use latest version of package in includeCargoDependencyFile
- discourage unwrap and expect
- render error handling docs directly from the dependency
- update errgonomic
- update errgonomic
- update errgonomic
- update errgonomic
- update errgonomic
- update errgonomic
- update errgonomic
- update errgonomic
- AGENTS
- bump deps
- update errgonomic
- update errgonomic
- fenced code blocks
- handle backticks in code fences
- render code blocks in agents output
- update errgonomic
- AGENTS
- AGENTS
- update errgonomic
- update errgonomic
- update errgonomic
- errgonomic & cargo-insert-docs
- exclude
- exclude
- exclude
- cache dir
- AGENTS
- AGENTS
- Cargo
- cargo clippy
- use mold in ci
- ci
- README
- tasks
- rumdl version
- mise
- AGENTS
- README
- AGENTS.project.md
- mise version
- fixlint
- guidelines
- guidelines
- the fix
- guidelines
- guidelines
- guidelines
- recursively read instructions
- guidelines
- update tracing-subscriber
- guidelines
- guidelines
- misc
- guidelines
- migrate to AGENTS.md
- remove error handling guidelines
- update helpful
- guidelines
- guidelines
- guidelines
- agent instructions
- git diff
- agent files
- agent files
- agent files
- lefthook stage_fixed
- add rust-version
- agent files
- agent files
- agent files
- agent files
- agent files
- agent files
- improve agent hooks
- claude files
- claude files
- claude files
- claude files
- claude files
- formatting
- formatting
- claude settings & lefthook
- improve post-init
- inception
- bump @std/toml
- README.ts
- skip generation of external links in README for non-public repositories
- format ignored packages
- normalizeGitRemoteUrl + toml
- [**breaking**] remove public tasks from lefthook.yml and mise.toml
- use fix:deps
- move readme.generate check higher
- repo name in Cargo.toml
- make gen:readme run every time (we can't know what other files README.ts will depend on)
- readme
- delete --if-exists
- do not introduce a newline in post-init.sh
- post-init
- post-init
- ask for package descrition, install lefthook
- use realpath
- use explicit dir in post-init
- lint:deps
- setup-files-to-remove
- license generation
- setup
- setup
- [**breaking**] add the correct mise.toml
- update description
- update packages

### Other

- resolve parts with Promise.all
- build parts array inline
- update file existence check
- add includeFileIfExists
- fix according to docs
- update rust-cache version
- default to stable toolchain
- remove matrix strategy
- update dependencies
- remove lint:docs
