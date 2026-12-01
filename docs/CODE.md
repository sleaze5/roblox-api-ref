# Code

These rules apply to all Rust, TypeScript, and CSS code. [ARCHITECTURE.md](./ARCHITECTURE.md) says which crate or folder owns the code, and [DESIGN.md](./DESIGN.md) says how to write styles. Log messages, errors, and test names also follow [WRITING.md](./WRITING.md).

## Self-documenting code

The code is the reference for its own details. The documents in `docs/` give rules and point to the code.

- Make the code explain itself with exact names, small functions that each do one thing, and an obvious structure.
- Write a detail that a reader needs in the code that it belongs to, not in `docs/`.

## Comments

- Do not write comments. Write code that is clear enough to need none.
- Add a comment only when the user explicitly asks for unusual behavior that would confuse a reader. Write it as a full sentence that ends with a period, as [WRITING.md](./WRITING.md#capitalization) describes.

## Naming

A name tells the reader what the code does without its implementation. These rules apply to every name: functions, methods, variables, parameters, fields, types, traits, constants, modules, files, CSS classes, and URL parameters.

- Name a thing by what it represents or does, not by its type or how it works.
- Name an API concept with the term that Roblox uses, as the [glossary](./WRITING.md#glossary) gives it, such as `member`, `enum_item`, and `data_type`.
- Write full words. Use acronyms that are words of their own, such as `API`, `URL`, `HTML`, `JSON`, and `CSS`.
- Follow the case convention of the language: `snake_case` for Rust functions and modules, `PascalCase` for types, and `camelCase` for TypeScript. Name CSS classes and files in kebab case.
- Start a function with a verb that says what it does. Start a boolean with `is`, `has`, `can`, or `should`, and state it positively.
- Name a collection in the plural, and a map by both sides, such as `class_by_name`.
- Use one verb for each concept across the codebase.
- Make a name match the behavior completely. Rename a name when its behavior changes.
- If no accurate name fits, the code probably does too much. Split it before you name it.

## Files and modules

- Split code into small, focused files. Group related files into folders. Do not let one file grow to hold unrelated logic.
- Import modules directly. Do not create barrel files.
- Write each Tailwind class name in full, never built from parts, because Tailwind scans `crates/site/src` and `src/client` for class names.

## Correctness

- Do not suppress lint or type errors. The workspace denies `unsafe_code` and every Clippy warning.
- Handle every error. Give an error from the network or a file the context that a developer needs to act, such as the URL or the path.
- Test behavior that the output depends on. Put Rust unit tests next to the code, Rust integration tests in `crates/<crate>/tests`, TypeScript tests next to their module as `<name>.test.ts`, and browser tests in `tests/browser`.
- When a change fixes a bug, add or change a test that fails without the fix.
- Do not trade correctness or determinism for a speculative performance improvement. Measure a performance change with the `bench` task.

## Simplicity

- Do not add abstractions, options, or parameters for hypothetical future needs. Add a parameter only when two callers pass different values.
- Search for an existing helper before you write one, and reuse or extend it. Never leave two implementations of the same behavior.
- Define a type, a value, or a URL that several modules need once, in the crate or module that owns it.
- Keep public interfaces minimal and typed. Export only what another module uses.
- Remove dead code, commented-out code, and debug output. When a change makes a function, field, export, or class unused, remove it in the same change.
- Follow the style of the surrounding code.

## Code checklist

- [ ] Each name follows [Naming](#naming).
- [ ] The code explains itself, and contains no comment that the user did not ask for.
- [ ] Each file has one focus, and no barrel file exists.
- [ ] Every error is handled, and no lint or type error is suppressed.
- [ ] Behavior that the output depends on has a test, and each bug fix has a test.
- [ ] No abstraction, option, or parameter serves only a hypothetical need.
- [ ] The change reuses existing helpers and leaves one implementation of each behavior.
- [ ] No dead code, commented-out code, or debug output remains. Nothing that the change made unused remains.
