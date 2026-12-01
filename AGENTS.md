# Roblox API Reference

An unofficial reference of the Roblox Engine API. It lists every class, member, enum, and data type, and shows what changed in each Roblox Studio build. It is a static site that the build generates from the API files of Roblox.

## Project metadata

Use this metadata wherever the site needs it.

```yaml
displayName: Roblox API Reference
name: roblox-api-ref
description: Unofficial Roblox Engine API reference. Search and browse every class, member, enum, and data type, and see what changed in each Roblox Studio build.
url: https://github.com/sleaze5/roblox-api-ref
siteUrl: https://rapi.sleaze.dev/
license: MIT

author:
    displayName: sleaze
    username: sleaze5
    url: https://github.com/sleaze5
```

## Technology stack

- Build: Rust, pinned in `rust-toolchain.toml`, in a Cargo workspace in `crates/`. Maud renders the pages, Serde reads and writes the data, reqwest and Tokio download the API files, Rayon renders pages in parallel, and minify-html minifies them.
- Search: a Rust engine compiled to WebAssembly with wasm-bindgen, over a compact binary index, `search.bin`
- Client: vanilla TypeScript `7` in `src/client`, with no framework
- Tooling: Vite+ (Vite, Rolldown, Oxlint, Vitest), Bun (runtime, package manager, `bun test`, and `bun fmt`), Cargo (rustfmt, Clippy), and Playwright
- Hosting: Cloudflare Pages and one Cloudflare Pages Function
- Design: Tailwind CSS `4`, Lightning CSS, Geist, Geist Mono, and Phosphor icons

Use this stack. Do not add a framework, library, or runtime dependency when the stack can solve the problem. Justify a necessary addition in the change summary.

## Tasks

Run every project command through Vite+ tasks. Bun and Rust, through `rustup`, are the only tools to install. Do not run Vite, Oxlint, Vitest, or `bun fmt` directly, and do not install Node.js or a global `vp`.

- Install the packages and generate the site data with `bun vp run setup`.
- List every task with `bun vp run`.
- Run a task with `bun vp run <task>`.
- Fix, check, and build the site with `bun vp run build`. Run the tests with `bun vp run test`, and the browser tests with `bun vp run test:browser` after a build.

[CI_CD.md](./docs/CI_CD.md#tasks) gives the rules for tasks and what each task does. Do not add or remove tasks unless the request requires it. If it does, state the pros and cons.

## Documentation

Read every document before you make a change. Each document owns one topic and links to the others instead of repeating them.

- [docs/ARCHITECTURE.md](./docs/ARCHITECTURE.md): the crates, the data sources, generation, the data formats, search, and the client
- [docs/CI_CD.md](./docs/CI_CD.md): tasks, workflows, caches, Roblox updates, dependencies, and deploys
- [docs/CODE.md](./docs/CODE.md): self-documenting code, comments, naming, tests, and code rules
- [docs/DESIGN.md](./docs/DESIGN.md): visual design, styling, page content, interaction, accessibility, and motion
- [docs/GIT.md](./docs/GIT.md): commits, branches, pull requests, issues, and merging
- [docs/HOSTING.md](./docs/HOSTING.md): Cloudflare Pages, the site origin, Markdown versions, and response headers
- [docs/WRITING.md](./docs/WRITING.md): all text, capitalization, the document format, and the glossary of terms

The documents give rules and point to the code. The code documents its own details, as [CODE.md](./docs/CODE.md#self-documenting-code) describes.

### Following the documentation

The documents are the law when you make a change, and strong suggestions when the user discusses one.

- When you make a change, follow every rule.
- When the user brainstorms, suggests an idea, or rethinks a part of the project, treat the rules as the current decisions, not as limits. Judge the idea on its merits. You may say which rule the idea would change, but never use a rule as a reason against the idea.
- The latest instruction of the user wins over a rule after the user confirms it. If an instruction conflicts with a rule, name the rule, list the benefits and trade-offs, and ask for confirmation before you make the change.

### Changing the documentation

Treat the documents as read-only. Change them only in these cases:

- Change `README` or `AGENTS.md` only when the user asks for a change to that file. `README` presents the project to readers, and `AGENTS.md` is the entry point for agents.
- Change a rule in `docs/` only after the user confirms it. When the user confirms an instruction that conflicts with a rule, update the rule in the same change, so that the documents match the code. Tell the user which rule you will update before you change it.
- An editable list in `docs/` starts with the italic line "_Editable list: …_". When your change adds, removes, or renames a part that the list names, or makes an entry wrong, update the entry without confirmation. Change only entries, never a rule, and state each changed entry in the change summary.

## Priorities

If rules conflict, the earlier item wins.

1. The site shows the API exactly as Roblox publishes it, and the update history stays correct.
2. Pages stay instant and readable without JavaScript.
3. The build stays static and deterministic, and does its work at build time.
4. The UI stays consistent and accessible.
5. Code stays in the correct crate or folder.
6. Code stays simple, readable, statically checked, and tested.

## Agents checklist

Before you change anything:

- [ ] You read every document in `docs/`.
- [ ] You read the code that you will change, its callers, and the closest existing pattern.
- [ ] You searched for a helper, a building block, or a task that already does the work.
- [ ] The request does not conflict with a rule. If it does, you asked for confirmation, as [Following the documentation](#following-the-documentation) describes.

After you change something:

- [ ] The change does only what the task asks, with no unrelated refactoring.
- [ ] The change passes the checklist of each document that applies: [Architecture](./docs/ARCHITECTURE.md#architecture-checklist), [CI/CD](./docs/CI_CD.md#cicd-checklist), [Code](./docs/CODE.md#code-checklist), [Design](./docs/DESIGN.md#design-checklist), [Git](./docs/GIT.md#git-checklist), [Hosting](./docs/HOSTING.md#hosting-checklist), and [Writing](./docs/WRITING.md#writing-checklist).
- [ ] `bun vp run build`, or at least the `fix` task, passed, and you read the full output. A change with a failed or skipped step is not done.
- [ ] `bun vp run test` passed. After a change to pages, styles, or client scripts, `bun vp run test:browser` also passed.
- [ ] The change summary states what the documents ask you to state, such as a new dependency, a new design pattern, or a changed entry of an editable list.
- [ ] The change summary reports what you could not verify, such as a Cloudflare preview.
