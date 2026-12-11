<!-- SPDX-License-Identifier: CC-BY-4.0 -->

# Review of the live companion — Kimi (k3), 4 December 2026

Scope: <https://dhilipsiva.dev/rights-nobody-has-to-earn/>, reviewed through its
local preview (`ui/scripts/serve.py`, the same `ui/dist` artifact the handover
ships), its source (`ui/src`, `ui/reason`), its tests, and the 18 browser
screenshots in `ui/artifacts/browser/`. This reviews the section itself; the
handover's host-side checks (real-host CSP, MIME, routing) are the website
repository's and were not re-performed.

## What this is

The website is the book's epistemology turned into a product. Where the book
says "don't trust the prose, run the rules," the companion makes that literal:
it ships the pinned Nibli engine and the full compiled constitution (25MB
gzipped, 127MB decoded) into a browser Web Worker and computes every verdict
on the reader's own device. `cases.json` is public and versioned and contains
**no expected answers** — the application cannot show you a precomputed
verdict, because none is packaged. A pending, cancelled, failed or incomplete
execution has no substitute result. Saved or shared progress must be replayed
live before it counts toward a tally. I have not seen another book —
interactive or otherwise — that binds itself to its claims this way at the
presentation layer.

## What is genuinely excellent

**The teaching sequence.** The front page is a game ("Pick a person. Walk
their forks."), which is a risk, but the *Start here* panel and the `/start/`
guided first run rescue it completely: seven steps of Nell's fork, each naming
the exact query and the verdict Chapter 1's pins require, with the semantics
stated once and correctly — TRUE is derivable, FALSE is not derivable (and
says nothing about the world), REFUSED means the record could not hold the
query at all. The `? vulnerable(Nell).` → REFUSED step is the single best
piece of science communication in the project: it teaches the fail-closed
lexicon in one line, interactively. The steps are checked against the actual
pin file by `test_inputs.py` with a planted-wrong-step sabotage control, so
the tutorial cannot silently drift from the constitution.

**`/design/`** — "the design in ten minutes" — is the best on-ramp the book
has, arguably better than the book's own opening for a cold reader. Every line
is a *quoted* article sentence, linked to its article and the chapter that
argues it, grouped under headings that quote Chapter 29's five commitments,
with tests holding every line to its source. It answers "so what does this
thing actually say?" in one screenful of scrolling, which the 97,000-word
manuscript cannot.

**`/limits/`** is the page I would show a skeptic first. Every open finding of
the adversarial audit with the claim it withholds ("No rule proves a reader
received anything, acted, or completed a remedy. Every duty is a leaf."), the
declared-defect status, and each chapter's "What this cannot settle," quoted
verbatim — on the primary navigation, not buried in an appendix. Projects
claim transparency constantly; publishing your own attack surface as a
first-class page is the real thing.

**The constitution pages** trace each article to its rule families in the
formal source, its governing contract or decision record, the pin files that
test it, *and* its comparative lineage through the Constitute Project
(Colombia 1991, Mexico 1917…). That is four provenance channels per article,
in plain language, cross-checked in both directions by the `articles_tests`.

**Craft.** Server-rendered HTML for every route before hydration; the whole
book reads with JavaScript disabled; real 404s (no soft-200 shell); the three
retired routes return proper 301s; search is noindex and absent from the
sitemap; every page has a Markdown counterpart, canonical/OG/Book structured
metadata, footnote backlinks and a manuscript-source link; `llms.txt`,
`llms-full.txt`, `content.json`, `game.json`, `cases.json`, `sitemap.xml` for
agent discovery. Themes, 390px layouts, 44px controls, skip links,
reduced-motion and measured contrast (4.5:1 / 3:1) all checked, with the
checks themselves honestly labelled "focused accessibility testing, not
certification." The QUINE typography (Plex + Space Grotesk, the terminal
eyebrows, the single orange accent) is distinctive and consistent across both
themes and all three breakpoints. "The tally scores the design, never the
person" is copy that does real philosophical work in nine words.

**The objection mechanics.** Every fork, joint, cost and dossier entry has a
"Raise an objection" link that opens a *prefilled* GitHub issue with the
entry's identity already in the body — and submits nothing automatically. This
is the contribution guide wired into the object it documents, at the exact
moment of disagreement. It is the best criticism-solicitation UX I have seen
on any publication.

## What is weak

1. **The published build carries a known browser crash.** `ui/README.md`
   records that Chrome 155 overflowed the worker call stack in the
   materializer's recursive join for `river:0` and `river:1` — the water
   claimant's records, the companion's only ecology person. The fix exists on
   a Nibli branch (`b2e1bc1`) and was measured working on 2026-12-03, but the
   note is explicit: until that branch merges and `engine.pin` moves, builds
   against the pinned `a490996` still carry the recursive join. The hero
   banner names the engine honestly (`Nibli a4909963639b`) — but a fork that
   reliably crashes the tab in Chrome is a production defect, and there is a
   quiet irony in it: 72% of the pin suite is ecology, and the one ecology
   record offered to readers is the one that can kill the worker. A project
   whose `:defect` markers flip the exit code when a defect is *fixed* should
   hold its own front page to the same standard: this wants either the pin
   bump or a visible known-issue note on the affected fork.

2. **Weight and unmeasured platforms.** 25MB down, 127MB decoded, plus a
   fresh knowledge base per move, with measured executions of 5–15 seconds on
   desktop Chromium/WebKitGTK. The handover says plainly: "Firefox, Safari and
   live execution on low-memory mobile hardware have not been measured." For a
   book whose subject is the person with nothing, the audience most likely to
   be on a low-end Android is exactly the audience for whom the game may not
   run. The book itself remains fully readable there (no-JS works, engine
   never loads on reader pages), which is the right degradation — but the
   companion's most distinctive feature is currently a desktop-class
   experience, and the site should say so on the game page rather than only in
   the handover.

3. **Vocabulary load.** fork / joint / lens / held / limited / fault / dossier
   is a coherent metaphor set, and the Start here panel teaches it, but the
   persistent header state (`held 3 · limited 2 · fault 0 · dossier 2/21`)
   will still be opaque to a first-time visitor, and "dossier" in the top nav
   is an anchor to the home page, which breaks the nav's
   every-item-is-a-page pattern.

4. **Small defects.** The person cards pluralize by template: "an ordinary
   week — 1 forks", "the water claimant — 1 forks". Trivial, but this is a
   site that sabotage-tests its tutorial steps; the untested surface shows.

5. **The game-first landing is a bet that mostly pays off but not for
   everyone.** A publisher or reviewer following the URL meets a game before
   a book. The *Start here* panel, `/design/` and `/read/` are all one click
   away, and the panel copy is good — but the reader path could be one notch
   more prominent for the "serious non-specialist" the proposal names.

## Engineering notes

The Dioxus code matches the repository's culture: `game_state.rs`'s phase
machine (Loading/Ready/Running/Complete/Cancelled/Failed/Incomplete) with no
substitute verdicts, stale-response rejection by request/selection IDs,
worker termination on cancel, history sanitization on load, `deny_unknown_fields`
on persisted state, and the compiled-inputs/precompute split in `ui/reason`
with development comparisons never reaching public data. The test investment
is real: an exhaustive browser reasoning matrix (`browser.py`), contrast and
desktop harnesses, source/compiled equality checks, and input tests with
sabotage controls throughout. CI exists for both web and desktop. The
artifact is 41MB on disk, engine and reader split so ordinary reading never
touches the engine.

## Ratings

- As a publishing platform for the book (reader, metadata, discovery,
  no-JS resilience): **9/10** — reference-quality static publishing; Markdown
  counterparts and llms.txt put it ahead of nearly every book site.
- As an interactive companion (the game): **8/10** — conceptually without
  peer, honestly labelled throughout; docked for the known live crash, the
  resource weight, and the unmeasured platforms.
- Design and copy: **9/10** — a coherent visual language that serves the
  argument, with the pluralization nit and the dossier-nav oddity the only
  slips I found.
- Overall: **8.5/10**, with the single most valuable fix being cheap: merge
  the materialize-join branch, bump `engine.pin`, and let the pinned engine
  the banner advertises be one that can run every fork it offers.

The verdict I keep returning to: this is the only book website I know where
the *failure modes are part of the exhibit*. FALSE stays FALSE, REFUSED stays
REFUSED, a crash is a crash and not a cached answer, and the limits page is
one click from everything. The site doesn't ask to be trusted. It asks to be
run. That is the book's whole argument, shipped.
