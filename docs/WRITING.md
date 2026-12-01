# Writing

These rules apply to all text in the project: page text, Markdown versions, tooltips, announcements, errors, test names, commits, pull requests, issues, and documents. They are based on ASD-STE100 Simplified Technical English. Other documents add rules for one kind of text:

- Comments in code: [CODE.md](./CODE.md#comments)
- Commits, pull requests, and issues: [GIT.md](./GIT.md)
- Where each text appears on a page: [DESIGN.md](./DESIGN.md)

Text from the API docs of Roblox is not ours. Show it as Roblox wrote it, as [DESIGN.md](./DESIGN.md#descriptions) describes. These rules apply only to the text that we write.

## Shorten every text

Verbose text is a defect. After you write a text, read it again and ask: "Can I say this with fewer words?" If yes, rewrite it and ask again. Stop when each word is necessary.

- Remove words that repeat the label, the heading, or the context.
- Remove filler: "please", "simply", "just", "currently", "successfully", "in order to", "at this time", "note that", and "make sure to".
- Remove a sentence that tells the reader what they already know or can see.
- Use one sentence when one sentence is enough, and a label when a label is enough.
- Use the shorter word with the same meaning: "use", not "make use of", and "can", not "is able to".

Remove words, not information. A short text that loses a term, a number, or a version that the reader needs is wrong.

## Tone

Write like a precise, friendly expert who respects the reader's time.

- Be precise. Name the exact API, version, or problem with the correct term.
- Be simple. A new Roblox developer must understand the text without help.
- Be friendly. Use a calm, direct voice. Say what happened and what to do. Do not blame, apologize, joke, or alarm.
- Keep the exact name, value, or version that an advanced reader needs.

## Words

- Use the [Glossary](#glossary) term for each concept that it names. Each term has one meaning, and each meaning has one term.
- Do not use a word that the glossary lists after "Not:" for that meaning.
- When a text needs a concept that the glossary does not name, add the term to the glossary in the same change.
- Use common words. Write "use", not "utilize", "start", not "initiate", and "help", not "facilitate".
- Use a verb to say what something does. Write "filter the members", not "perform a filter of the members".
- Do not use phrasal verbs, such as "set up", "carry out", or "find out". Write "configure", "do", or "find".
- Do not use slang, idioms, jokes, or figures of speech.
- Do not use vague words, such as "stuff", "things", "various", "handle", or "etc.". Name the items.
- Keep a noun cluster to 3 words at most.

## Sentences

- Write one idea in each sentence.
- Keep an instruction to 20 words at most, and a description to 25 words at most.
- Use the active voice. Write "Roblox removed the class", not "The class was removed".
- Use the simple present, the simple past, or the simple future. Do not use "-ing" forms as verbs, except in progress text such as "Preparing the search index…".
- Keep "the", "a", and "this". Only labels, headings, and button text may drop them.
- Do not use contractions or exclamation marks. Use US spelling, such as "color".
- Write a number with digits and its unit, such as "500ms" or "20 updates".
- Do not use semicolons, em dashes, or parentheses for a second idea. Write a second sentence.

## Capitalization

Use sentence case by default: capitalize only the first word and the words that are always capitalized. Keep every name in its own case.

- Use sentence case for page text: headings, labels, buttons, tooltips, placeholders, tags, and menu rows, such as "Copy link" and "Inherited members".
- Use sentence case for document headings, commit messages, and the titles of pull requests and issues.
- Start each sentence of a comment or a document with a capital letter. When a sentence starts with a code name, keep the case of the name.
- Keep the capitals of proper nouns, such as Roblox, Roblox Studio, Creator Hub, Luau, Cloudflare, and GitHub.
- Write acronyms and initialisms in capitals, such as API, URL, and ID.
- Write API names exactly as Roblox writes them, such as `GetTouchingParts`, `BasePart`, and `Enum.KeyCode`.
- Write code names, file names, and technical values in their exact case, such as `roblox-versions.json` and `AGENTS.md`.

## Instructions

An instruction tells the reader to do something, such as a recovery step in an error or a step in a document.

- Start the instruction with a verb in the imperative, such as "Check the spelling."
- Write one instruction in each sentence. Join two actions only when the reader can do either, such as "Check the spelling, or clear the filter."
- Put a condition before its instruction: "If the page does not load, refresh it."
- Write steps that must happen in order as a numbered list.

## Descriptions

A description tells the reader what something is or does, such as a page lead, a fact tooltip, or a pull request description.

- Put the most important information first.
- Write one topic in each paragraph, with at most 6 sentences.
- Use a list for 3 or more parallel items.
- Say what something does and why. Do not say how the code does it.

## Page text

- Start a button label or menu item with a verb, such as "Copy link" and "Clear filters".
- Give an action the same words in the button, the tooltip, and the announcement, such as "Copy link" and "Link copied".
- Write an error as what happened, then what the reader can do, such as "Nothing matches `query`. Check the spelling, or clear the filter."
- Write a fact tooltip as one short sentence that ends with a period, such as "Classes that inherit directly from this class." Write the tooltip of a control without a final period.
- Write a page lead as one sentence.
- Do not join metadata with middle dots. Put each value in its own element.
- Use the ellipsis character "…" for truncation and progress text, never three periods.
- Write dates in UTC with a three-letter month, a two-digit day, and a four-digit year, such as "Oct 05, 2026". Where the year is already shown, drop it: "Oct 05". Write a month alone with three letters too, such as "Oct".
- Write a version as Roblox Studio writes it, with its upload name, such as "Roblox Studio 0.744.0.7441077 (version-7aaa6838d36c4448)".

## Documents

These rules apply to `AGENTS.md` and every file in `docs/`.

- Give rules, and point to the code for its details, as [CODE.md](./CODE.md#self-documenting-code) describes.
- State each rule once, in the document that owns its topic. Link to it from other documents instead of repeating it.
- Start with a `#` title and one paragraph that says what the document covers and links to related documents.
- Use `##` for sections and `###` for subsections. Do not use deeper headings.
- Use only paragraphs, lists, numbered lists for ordered steps, checklists, links, inline code, code blocks, and italics. Do not use tables, bold text, HTML, quotes, or callouts.
- Write files, paths, commands, code names, tokens, and values in inline code.
- Indent a nested list by 4 spaces.
- Start an editable list with the italic line that [AGENTS.md](../AGENTS.md#changing-the-documentation) gives.
- End the document with its checklist, named after the document, such as "Code checklist". Write each item as a short statement that is true when the change is correct.

## Glossary

_Editable list: keep its entries current without confirmation, as [AGENTS.md](../AGENTS.md#changing-the-documentation) describes._

Each entry gives a term and its meaning. The words after "Not:" must not name that meaning. The terms follow Roblox, so that a reader finds the same word here and in Roblox Studio.

### API

- API: The Roblox Engine API, as the API dump lists it. Not: engine reference (for the whole API).
- class: A Roblox engine class, such as `Part`. Not: object, type (for a class).
- service: A class that Roblox tags Service. The site counts services under classes.
- superclass: The class that a class inherits from. Not: parent class, base class.
- subclass: A class that inherits directly from a class. Not: child class.
- sibling: A class with the same superclass. Not: peer.
- member: A property, method, event, or callback of a class. Not: field, API (for a member).
- property: A member that holds a value. Not: field, attribute.
- method: A member that a script calls. Not: function (for a member).
- event: A member that fires a signal. Not: signal (for a member).
- callback: A member that the engine calls with a function that a script sets.
- parameter: An input of a method, event, or callback. Not: argument.
- return value: The output of a method or callback. Not: result.
- inherited member: A member that a class gets from a superclass. Not: base member.
- enum: A Roblox enum, such as `Enum.KeyCode`. Not: enumeration.
- enum item: One value of an enum. Not: enum value, enum member.
- data type: A type that a property, parameter, or return value uses. The site groups data types into primitive types, group types, and Roblox types. Not: value type.
- signature: The Luau line that names a member and its types.
- tag: A label from the API dump, such as Deprecated or Read only. Not: flag, attribute.
- security level: The script security that a member needs, such as Plugin security. Not: permission.
- audience: The scripts that can use a member, from its security level: game scripts, plugins only, the command bar only, or Roblox only.
- facet: A value that the build derives from the API dump: a data type, tag, property category, security level, capability, thread safety level, or memory category.
- uses: The members that use a class, enum, data type, or facet. Not: references, usages.
- deprecated: A state that Roblox sets on an API, with the Deprecated tag. Not: obsolete, legacy.

### Updates

- version: One Roblox Studio build, such as `0.744.0.7441077`. Not: release (for a build).
- upload name: The name of a build on the CDN, written `version-<hash>`. Not: GUID.
- update: The changes from one tracked version to the next, with its own page. Not: changelog, patch, release.
- rebuild: An update with no changes.
- added, removed, and changed: What an update did to an API. Not: new, deleted, modified.
- unrecorded: An addition or description change that the update history could not see.
- history: The list of updates that touched an API. Not: timeline, log.

### Sources

- API dump: `Full-API-Dump.json`, or `API-Dump.json` for older builds. Not: API JSON, dump file.
- API docs: `en-us.json` from the API docs archive of a build. Not: documentation (for the source file).
- description: The text that the API docs give for an API. Not: summary, documentation (in page text).
- code sample: A Luau sample from the API docs. Not: example, snippet.
- Creator Hub: The Roblox documentation site at `create.roblox.com`. Not: DevHub, developer hub.
- Roblox Studio: The Roblox editor. Write "Studio" after the first use. Not: the editor.

### Actions

- Filter: Narrow a list to the rows that match. Not: search (for a list on the page).
- Search: Find any API in the search dialog. Not: filter (for the dialog).
- Copy: Put a link or a code sample on the clipboard.
- Clear: Empty a filter field, or remove every filter.
- Collapse and Expand: Hide or show the rows of a group.
- Open on Creator Hub: Open the Creator Hub page of an API. Not: view on Creator Hub.

## Writing checklist

Check each text that the change adds or changes. If an item fails, rewrite the text.

- [ ] Each concept uses its glossary term, and no word after "Not:" names that meaning.
- [ ] A concept that the glossary does not name has a new glossary entry.
- [ ] Each action has the same words in each place.
- [ ] No word has a more common alternative. No slang, idioms, vague words, or phrasal verbs.
- [ ] No noun cluster has more than 3 words.
- [ ] Each sentence has one idea, uses the active voice and a simple tense, and keeps its articles.
- [ ] Instructions have 20 words or fewer. Descriptions have 25 words or fewer.
- [ ] Conditions come before their instructions. The most important information comes first.
- [ ] No contractions, exclamation marks, parentheses for a second idea, semicolons, or em dashes. US spelling. Numbers as digits with units.
- [ ] Each text uses the case that [Capitalization](#capitalization) gives, and each API name keeps the case that Roblox gives it.
- [ ] You read the text again, and no word can go without the loss of a fact or of clarity.
- [ ] The text follows the rules for its kind: [Page text](#page-text), [Documents](#documents), [CODE.md](./CODE.md#comments), or [GIT.md](./GIT.md).
