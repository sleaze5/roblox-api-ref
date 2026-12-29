# CI/CD

This file gives the rules for the tasks, the workflows, the caches, Roblox updates, dependencies, and deploys. `vite.config.ts`, the workflows in `.github/workflows/`, and the actions in `.github/actions/` hold the details. [ARCHITECTURE.md](./ARCHITECTURE.md#generation) says what generation does, [HOSTING.md](./HOSTING.md) says how Cloudflare serves the site, and [GIT.md](./GIT.md) covers how a change reaches `main`.

## Tasks

`run.tasks` in `vite.config.ts` defines every task. Vite+ runs the tasks in `dependsOn` first and caches task results. CI runs the same tasks as a local build.

- `bunfig.toml` sets `run.bun`, so `bun vp` runs `vp`, and every tool that it starts, on Bun instead of Node.js.
- In a task command, start a tool with `bun vp <command>`, and run another task with a bare `vp run <task>`. Vite+ runs a bare `vp run` in the same task graph. `bun vp run` inside a task starts a nested runner, which fails.
- Run Rust through `cargo rapi <command>`, the alias in `.cargo/config.toml` for the release build of the `rapi` binary.
- Set `cache: false` on a task that uses the network, writes source files, or runs a server.
- Vite+ cannot see the files that a Bun or Cargo process reads. Give every other task that runs Bun `sourceInput` in `cache.input`.
- `vp run` passes only the variables in `cache.env` to a cached task. List every variable that a cached task reads, such as `SITE_ORIGIN` and `CF_PAGES_URL`.
- Run a task with `--ignore-depends-on` to skip `gen` when `src/generated/` and `data/` are already current.

### Task list

_Editable list: keep its entries current without confirmation, as [AGENTS.md](../AGENTS.md#changing-the-documentation) describes._

- `setup`: installs the packages and runs `gen`.
- `dump:update`: records a new Roblox version, as [Recording updates](./ARCHITECTURE.md#recording-updates) describes.
- `deps:update`: updates the dependencies, as [Dependencies](#dependencies) describes.
- `dump`: downloads the API files of the current version.
- `gen`: runs `dump`, then generates `src/generated/`. It is never cached.
- `dev`: runs `gen`, then starts the Vite dev server. A change to `crates/`, `data/`, `diffs/`, or `roblox-versions.json` restarts `cargo rapi dev` and reloads the page.
- `build`: runs `fix`, builds the client with Vite, and renders the site into `dist/`.
- `dist`: runs `gen`, then the same Vite build and render as `build`, without `fix`. It never changes source files. Cloudflare deploys with it.
- `preview`: runs `build`, then serves `dist/` through the Markdown negotiation.
- `format:check` and `format:fix`: run `cargo fmt` and `bun fmt` with the `fmt` options in `vite.config.ts`.
- `clippy`: runs Clippy with every warning as an error.
- `lint:check` and `lint:fix`: run Clippy and Oxlint.
- `typecheck`: typechecks without lint or format.
- `web:check`: runs `vp check --no-fmt`, which lints and typechecks.
- `check`: runs `format:check`, `clippy`, then `web:check`.
- `fix`: runs `lint:fix`, `format:fix`, and `check`, in that order.
- `rust:test`: runs `dump`, then the Rust tests in the release profile. The integration tests in `crates/core/tests` and `crates/site/tests` generate and render the site from `data/` and `diffs/`.
- `web:test`: runs `gen`, then Vitest. `test:watch` runs Vitest in watch mode.
- `test`: runs `rust:test` and `web:test`.
- `test:browser`: runs the Playwright tests in `tests/browser` against `dist/` through the preview server. Build first. It also checks that every class in the built pages and the client scripts has CSS rules.
- `bench`: measures generation, the client build, rendering, search and filter latency, payload sizes, and peak memory. It builds the client into `node_modules/.cache/bench-dist` with `RAPI_RENDER=0`, then times `cargo rapi render` alone.
- `ci`: runs `check`, `test`, and a build. It never changes files.

## Workflows

CI is modular. Each step has one definition in an action, and every workflow that needs the step reuses it.

- Define each setup step once, in an action in `.github/actions/`. Never copy it into a workflow.
- Require only the `build` job of CI in branch protection. It passes when every job that ran passed.
- `main` accepts a commit only after `build` passes on it, so CI does not run again on pushes to `main`. A repository admin can bypass that rule only by merging a pull request.
- Select the jobs from the changed files with the `changes` action. Markdown selects no job. Any path that the action does not know, such as a workflow, and an empty diff select every job.
- A push made with `GITHUB_TOKEN` does not start workflows. A workflow that commits lands its commit with the `land` action.
- Workflows do not open pull requests, because GitHub holds the workflow runs of a pull request that `GITHUB_TOKEN` opens until a person approves them.
- A re-run of a workflow run uses the commit and workflow files of that run. After a workflow fix, start a new run.

### Workflows and actions

_Editable list: keep its entries current without confirmation, as [AGENTS.md](../AGENTS.md#changing-the-documentation) describes._

Workflows:

- CI, `ci.yml`: runs on every push to a branch other than `main`, every fork pull request, and by hand, where it checks everything or only what changed. `generate` runs on every change, `clippy` when Rust changed, and `rust-test` when Rust or the data changed. After `generate`, `format` runs on every change, because `bun fmt` sorts Tailwind classes with `src/generated/fonts.css`. `web-check` runs when Rust or the client changed. `web-test` and `site`, which builds `dist/` and runs the browser tests, run for any change other than Markdown. `build` sums up the result.
- Check for a new Roblox version, `release.yml`: runs every hour at minute 23 and by hand, as [Roblox updates](#roblox-updates) describes. GitHub drops many scheduled runs at minute 0.
- Update dependencies, `deps.yml`: runs every Monday and by hand, as [Dependencies](#dependencies) describes.
- Warm caches, `cache.yml`: saves the caches on `main`, as [Caches](#caches) describes.
- Dependabot, `dependabot.yml`: turns on auto-merge for Dependabot pull requests, so that they merge when CI passes. After each push to `main`, it updates each Dependabot pull request that is behind `main` and starts CI on it, because `main` accepts only branches that are up to date.

Actions:

- `setup-bun`: installs the Bun version in `devEngines` and runs `bun install --frozen-lockfile` with the Bun install cache.
- `setup-rust`: installs the toolchain in `rust-toolchain.toml` and restores the compiled dependencies of one kind of build: `check` for Clippy, or `release` for `rapi` and the tests.
- `api-data`: restores `data/` for the last version in `roblox-versions.json`.
- `generate`: caches `src/generated/`, `data/`, and the `rapi` binary under a hash of every file that `gen` reads. On a hit, it only looks up the key. Otherwise, it builds `rapi` and runs `gen`.
- `generated`: restores the `generate` cache in a later job and sets `RAPI_BIN`, so that the job needs no Rust toolchain.
- `changes`: selects the parts to check from the files that changed since the merge base: `rust` for the Cargo workspace, `data` for `roblox-versions.json` and `diffs/`, and `web` for the client, the edge, the tests, the scripts, and the packages.
- `playwright`: installs Chromium for the Playwright version in `package.json`, with the browser cache.
- `land`: pushes a commit to a branch, starts CI on that branch for what the commit changes, pushes the same commit to `main` when CI passes, and starts Warm caches.

## Caches

Caches make CI faster without changing its result.

- A run restores only the caches of its own branch and of `main`. Only `main` saves the Cargo caches.
- Warm caches saves the Cargo caches, the `generate` cache, and the compiled Rust tests on `main`. It runs on each push to `main`, after each landed commit, every week, and by hand.
- Checkout gives every source file a new time, so Cargo builds the workspace crates again in every job. The Cargo cache keeps only the dependencies.
- When `gen` starts to read a file, add the file to the key of the `generate` action.

## Roblox updates

- The hourly run compares the LIVE Studio version with the last entry in `roblox-versions.json`, and stops before any setup when they match. A run that a person starts always looks for a new version.
- It records each new version with `dump:update` and lands it through the `release/update` branch.

## Dependencies

- Dependabot updates the GitHub Actions, the packages in `package.json`, and the crates in `Cargo.toml` every week, within the same major version.
- Dependabot cannot update npm aliases, such as `vite`, and `vite-plus` must move with that alias, so Dependabot ignores both. It also ignores the Bun version and the Rust toolchain.
- `deps:update` updates each package in `package.json`, and the Bun version in `devEngines`, to the newest release with the same major version. It skips deprecated releases. It sets the `vite` alias to the version that the new `vite-plus` depends on. A prerelease moves along its own line, such as `2.0.0-rc.15` to `2.0.0-rc.16`, or to the stable release of the same version. It also moves `rust-toolchain.toml` to the newest stable Rust, and `rust-version` in `Cargo.toml` with it.
- `bun scripts/deps/update.ts --uncovered` updates only what Dependabot ignores. Update dependencies runs it every Monday. A run that a person starts updates everything, including `cargo update`. The workflow lands the commit through the `deps/update` branch.
- Pin `wasm-bindgen` and `wasm-bindgen-cli-support` to the same exact version, because the generated glue must match the library.
- `package.json` is the only place that names the Bun version.

## Deploys

- Cloudflare Pages deploys every push to `main` as production, and every push to another branch as a preview. No GitHub workflow deploys.
- Cloudflare runs `bash scripts/cloudflare-build.sh` with `SKIP_DEPENDENCY_INSTALL=1` and no `BUN_VERSION`, and serves `dist/`. The script installs the Bun version in `devEngines`, `rustup` when it is missing, and the toolchain in `rust-toolchain.toml`. Then it runs `bun install --frozen-lockfile` and `bun vp run dist`.
- The Cloudflare build does not check or test, because CI passed on every commit that reaches `main`.
- Do not precompress files. Cloudflare compresses responses itself.

## CI/CD checklist

- [ ] Each setup step has one definition in an action, and every workflow that needs it reuses it.
- [ ] Each new task has the correct `cache` setting, `cache.input`, and `cache.env`.
- [ ] The `changes` action selects every job that a changed path needs.
- [ ] The key of each cache covers every file that its work reads.
- [ ] No workflow opens a pull request or pushes to `main` without the `land` action.
- [ ] The Bun version is only in `package.json`, and the wasm-bindgen versions match.
