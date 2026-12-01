# Hosting

This file says how Cloudflare Pages serves the site: the site origin, the Markdown versions of pages, the edge Function, and the response headers. [CI_CD.md](./CI_CD.md#deploys) says how a commit becomes a deploy, and [ARCHITECTURE.md](./ARCHITECTURE.md) says how the build writes `dist/`.

The site is a static build on Cloudflare Pages at `https://rapi.sleaze.dev/`. GitHub holds the source and runs the automation. Cloudflare builds and serves `dist/`.

## Site origin

- `site_origin` in `crates/site/src/context.rs` resolves the origin at build time from `SITE_ORIGIN`, then `CF_PAGES_URL`, then `http://localhost:5173`.
- Production sets `SITE_ORIGIN` in Cloudflare. A preview uses its own `CF_PAGES_URL`.
- Every absolute URL in pages, Markdown, the sitemap, the feed, and JSON-LD uses this origin. Do not hardcode the production domain.
- Tests render with their own origin, not a literal production origin.

## Markdown versions

- Every page has a Markdown version. Its URL is the page URL without the trailing slash, followed by `.md`.
- The Markdown version of the home page is `llms.txt`, and the Markdown version of the not found page is `404.md`.
- Write absolute links in Markdown, so that the same Markdown works from any URL.

## Content negotiation

`functions/_middleware.ts` is a Cloudflare Pages Function that negotiates Markdown with `src/edge/negotiate.ts`. `bun vp run preview` serves `dist/` through the same negotiation.

- A page request that prefers `text/markdown` in its `Accept` header gets the Markdown version from the same URL, or `404.md` with status 404 when the page does not exist.
- Other page requests get the HTML with a `Link` header that points to the Markdown version.
- A request that accepts neither HTML nor Markdown gets status 406.
- Every negotiated response has `Vary: Accept`.
- `public/_routes.json` keeps the Function off `/assets/`, every Markdown file, the feed, and the files at the site root, so that those requests stay free static requests. Every page route must run the Function.

## Caching and headers

- `public/_headers` caches the files in `/assets/` for 1 year as immutable, because their names change with their content.
- Cloudflare removes the `ETag` from HTML. The Function stamps every page and its Markdown with `Last-Modified`, set to the build time from `src/generated/build.json`, and answers 304 to `If-Modified-Since` from the same build.
- Keep page URLs with a trailing slash, because each page is a folder with an `index.html`. Files keep their extensions without a trailing slash.

## Feed

- The build writes an Atom feed of the 20 newest updates to `/updates.xml`.
- Every page except the not found page links to the feed.
- `public/_headers` serves the feed as `application/atom+xml`.

## Hosting checklist

- [ ] Every absolute URL comes from the site origin. No production domain is hardcoded.
- [ ] Each new page has a Markdown version with absolute links.
- [ ] Each new page route runs the Function, and each new static file is in the exclusions of `public/_routes.json`.
- [ ] Hashed assets stay immutable, and pages keep `Last-Modified` and `Vary: Accept`.
