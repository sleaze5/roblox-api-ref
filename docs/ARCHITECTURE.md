# Architecture

This file says which crate or folder owns which code, where the data comes from, and gives the rules for generation, the data formats, search, and the client. [CODE.md](./CODE.md) says how to write the code, [HOSTING.md](./HOSTING.md) covers how Cloudflare serves the output, and [DESIGN.md](./DESIGN.md) covers the pages.

The Rust build is the site. It reads the API files of Roblox, shapes them, and writes static pages. The TypeScript client only adds search, filters, and conveniences to pages that work without it.

## Data sources

The build reads three files for each Roblox Studio build:

- The API dump: `https://setup.rbxcdn.com/${version}-Full-API-Dump.json`
- The API docs: `en-us.json` inside `https://setup.rbxcdn.com/${version}-content-api-docs.zip`
- The Studio class icons: the dark `Shared\InsertableObjects\Dark\Standard\<Class>@3x.png` files inside `https://setup.rbxcdn.com/${version}-content-studio_svg_textures.zip`

Follow these rules for the data sources:

- Show only what these files contain. Do not write, summarize, or complete API data or descriptions by hand.
- Only Studio uploads include the API dump and the API docs. Read versions from the `WindowsStudio64` channel.
- Read single entries out of a zip archive with HTTP range requests. Do not download the whole archive.

## Crates and folders

_Editable list: keep its entries current without confirmation, as [AGENTS.md](../AGENTS.md#changing-the-documentation) describes._

- `crates/routes`: the URL of every page, shared by the renderer and the search engine.
- `crates/core`: the API model, the dump and diff formats, and generation. It normalizes the API dump, applies the API docs, and builds the update history, the statistics, the class icon sprite, and the search index. `core::js` reproduces the JavaScript behavior that the output depends on, such as `Intl.Collator` name order, number formatting, and date formatting.
- `crates/search`: the search engine and the binary index format.
- `crates/search-wasm`: exposes the search engine to the browser as `Search` and `Matcher`.
- `crates/site`: the Maud templates of every page, their Markdown versions, head tags, the feed, the sitemap, the site pages, and the build that writes `dist/`.
- `crates/dump`: downloads the API files and computes diffs.
- `crates/cli`: the `rapi` binary. `cargo rapi help` lists its commands.
- `src/client`: the scripts that run in the browser.
- `src/edge`: the Markdown negotiation for Cloudflare and for `bun vp run preview`.
- `src/styles`: the CSS.
- `src/generated`: the output of the `gen` task. Do not edit or commit it.
- `vite/`: the Vite plugin that runs `rapi`, and the preview server.
- `functions/`: the Cloudflare Pages Function.
- `scripts/`: font subsetting, dependency updates, the benchmark, and the Cloudflare build.
- `tests/browser`: the Playwright tests of the built site.

## Build time

- Do the work at build time, not at runtime. Parse, index, and shape the API data during generation, in Rust.
- Write markup in the Maud templates in `crates/site`. Every page also has a Markdown version, rendered from the same data.
- Keep the output deterministic: the same data must build the same files. Sort names with `core::js::compare_names` wherever the site shows names in order.
- Build every derived value, such as facets, statistics, and the update history, into the generated data. Pages only read it.
- Keep each URL in `crates/routes`. Do not build a page URL anywhere else.

## Generation

The [tasks](./CI_CD.md#tasks) run generation in this order:

1. `dump` downloads the API dump, the API docs, and the Studio class icons of the last version in `roblox-versions.json` into `data/`, unless they are already there. It saves the icons as base64 in `Studio-Icons-<hash>-<channel>.json`, and deletes every other dump, API docs, and icons file in `data/`.
2. `gen` runs `cargo rapi gen` and `bun scripts/fonts.ts`. They write what the client and the edge import into `src/generated/`: the search index, the search engine and its glue, the icon sprite, the favicon, the icon masks, the class icon sprite, the subset fonts, `build.json`, and `pages.json`.
3. `cargo rapi render` generates the site data and writes every page, its Markdown version, the feed, the sitemap, `robots.txt`, and `opensearch.xml` into `dist/`. It fills the `index.html` that Vite built, and reads hashed asset URLs from the Vite manifest.

- Build the search engine through Cargo for `wasm32-unknown-unknown` with the `wasm` profile, and use wasm-bindgen as a library.
- In development, the `pages` plugin in `vite/pages.ts` renders each page on request through one long-lived `cargo rapi dev` process. When `RAPI_BIN` names a built `rapi` binary, the plugin uses it instead of `cargo rapi`.

## Versions and diffs

`roblox-versions.json` and `diffs/` are the update history. Commit both. Do not commit API dumps, API docs, or Studio icons.

- `roblox-versions.json` lists every version that the site published, oldest first. The last entry is the current version. Each entry names a Studio build by its `version` and `hash`, with its publish date.
- `diffs/<version>.json` holds the changes from the previous entry in `roblox-versions.json` to `<version>`.
- Only `cargo rapi dump-update`, `cargo rapi diff`, and `cargo rapi backfill` write these files. Do not edit them by hand.
- A diff lists changes in the shape of the API dump. `element` is `Class`, `Member`, `Enum`, or `EnumItem`, and `type` is `Add`, `Remove`, or `Change`. `value` holds the dump entry after the change, or before the change for `Remove`. A `Change` also lists each changed dump field with its `before` and `after` values.
- An added class or enum also gets an `Add` for each of its members or items. A removed class or enum does not list its members or items.
- A diff also lists `descriptions`: each description in `en-us.json` that was added, changed, or removed for an API that exists in the new version. `part` is `description`, `parameter`, or `return`, and `before` and `after` hold the HTML, or `null`. A member or enum item change also holds its dump entry in `value`.
- A diff without `descriptions` did not record them. The site shows its description changes as not recorded, and leaves the diff out of the description statistics.
- A diff may list `unrecorded`: `Add` entries for APIs that exist from that version on, but that no earlier diff could see. The site shows their addition as unrecorded.
- An update with no changes is a rebuild.

### Recording updates

- `cargo rapi dump-update` reads the LIVE `WindowsStudio64` version from `clientsettings.roblox.com`. When that build is newer than the last version in `roblox-versions.json`, it downloads both API dumps and both API docs, writes the diff, and appends the build to `roblox-versions.json`.
- Skip a new version until its API dump and API docs are on the CDN.
- When `roblox-versions.json` is empty, start from the Studio build before the live one in [version-history.json](https://github.com/MaximumADHD/Roblox-Client-Tracker/blob/roblox/version-history.json).
- `cargo rapi diff <from> <to>` writes the diff between two tracked versions again.
- `cargo rapi backfill` adds every build in [RobloxAPI/build-archive](https://github.com/RobloxAPI/build-archive) that is older than the first tracked version, one for each version. Builds before 0.553 have no full dump, so backfilled diffs and the diff into the first tracked version compare the standard `API-Dump.json`. Backfilled diffs have no `descriptions`. The diff into the first tracked version lists the APIs that only the full dump has in `unrecorded`.

## Search

- Search and the list filters share one scorer, in `crates/search`. Change it there, never in TypeScript.
- The client loads the search engine and `search.bin` when the search dialog opens, not before.
- Keep the index format in `crates/search`. The `gen` task writes it, and the engine reads it.

## Client

- Every page renders, links, and expands without JavaScript. Client scripts add search, filters, and conveniences.
- Write every filter and search query to the URL, and restore it from the URL when the page loads.
- Keep the scripts of a feature in its folder in `src/client`, such as `src/client/search`.
- Do not copy token values into TypeScript. Read them from the computed style.

## Architecture checklist

- [ ] Each change is in the crate or folder that owns its capability.
- [ ] The site shows only data from the API dump, the API docs, and the Studio icons. No API data or description is written by hand.
- [ ] The work happens at build time in Rust, and the output stays deterministic.
- [ ] Page URLs come from `crates/routes`, and search scoring stays in `crates/search`.
- [ ] `roblox-versions.json` and `diffs/` change only through `rapi` commands.
- [ ] Every page still works without JavaScript, and every filter is in the URL.
