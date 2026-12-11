<!-- SPDX-License-Identifier: CC-BY-4.0 -->

# Review — Kimi (k3), 3 December 2026

Scope: the whole repository, not a single chapter — the constitution, the pin
suite, the Rust verifier, the book, and the claims the README makes about all
of them. Most reviews in this directory read the manuscript; this one also
read the machinery.

## What this actually is

Beneath the book pitch sits something rarer: a constitution treated as a
regression-tested artifact. The design's load-bearing claims are compiled into
7,599 Nibli rules over 93 predicates (57 of them `derived_only`), and every
claim a chapter makes is guarded by executable pins whose flipped verdict
means the prose has started lying. The separation that matters is enforced
three times over: a fail-closed lexicon (unknown words are compile errors), an
`admits(...)` roster closing what may be written to the record, and
`derived_only` declarations closing what may never be asserted. This is the
21-entry vocabulary of the earlier drafts grown up: you cannot write
"guilt", you can only derive it.

The single most elegant device in the whole design is the firewall described
in `book-1/source/3-spine.md`: the floor's nine rights are derived *inside
personhood's dependency cone* (stratum 8), so any rule that punishes a person
for exercising a floor right becomes an unstratifiable negative cycle — the
engine refuses to load it. Non-derogability is not a promise here; it is a
type error. That is a genuinely novel use of stratification as a
constitutional device, and I have not seen it anywhere else.

## The engineering

`src/pin.rs` and `src/runner_pool.rs` are unusually careful code. The pin
language is designed to be hostile to vacuous passes: mandatory
`:expect-pins` floors, unconsumed directives as errors, `:defect` markers that
flip the exit code when the defect is fixed (forcing a conscious pin update),
counterfactual edits that must match exactly one statement block, contradiction
scans whose *incompleteness* is a harness failure. First-failure-wins
cancellation survives grouped scheduling, and the subtle parts have unit
tests. The generator families are idempotent and region-scoped, with tests
proving unrelated constitution regions are byte-untouched. 173 Rust tests,
mutation testing (`tools/mutation.py`), and a clingo cross-engine replay
(`tools/second_engine.py`). This is more self-skeptical tooling than most
production systems get.

But the operational layer is fraying at the edges:

- **Toolchain drift.** `rust-toolchain.toml` and `Cargo.toml` say 1.96;
  `flake.nix` pins 1.94.0 with a comment claiming it matches, and
  `ci.yml`'s `RUST_TOOLCHAIN` says 1.94.0 too. `nix develop` hands you a
  cargo that cannot build the crate. Exactly the kind of small lie this
  project exists to catch in prose — living in its own dev shell.
- **The engine pin is decorative.** `bootstrap.sh` prints a NOTE on mismatch
  and exits 0. `verify.sh` builds whatever `./engine` points at, dirty or
  not. As I read it, the checkout sits at `b2e1bc1`, not the pinned
  `a490996`. The README says the difference is one smoke-test expectation,
  but *nothing in the pipeline knows that* — the claim is maintained by
  hand, which is precisely the failure mode the pin was meant to retire.
- **`cargo deny` checks advisories nowhere.** The `just deny` recipe runs
  only `licenses bans sources`; neither GitHub workflow invokes it. The
  `deny.toml` header describes an advisories gate that does not exist.
- **The verify loop misses its own target by 4×.** 19m39s against a
  five-minute goal, ~20GB peak RAM, 992MB of test corpus, a 29MB
  `suites.json` no human can review in a diff, and a CI test job forced to
  `--test-threads=1` because every test loads the whole 57MB constitution.
  The README is admirably honest about all of this — but a 20-minute gate
  is a nightly ritual, not a pre-commit habit, and the workflow demands the
  latter.

## The 90,227 pins, honestly

The headline number overstates distinct assurance by roughly an order of
magnitude, and the repository half-admits it. 65,219 of 90,276 pins (72%)
come from one generated family (ecology) replaying the same ~8-verdict check
across a combinatorial matrix of field omissions and value conflicts — the
32 `conflicting-fields-N` cases per power test one behaviour 32 times with
different field names. The method chapter refuses aggregate scores on
principle, yet the README headlines the aggregate count. The real assurance
is: ~1,486 hand-written chapter pins guarding actual prose claims, 117
counterfactual bases proving each wall is load-bearing (delete the
independence conjunct, watch the bad thing complete), the mutation runs, and
the second-engine replay. That is still an impressive portfolio. It does not
need the inflated number, and the inflation slightly undercuts the project's
own rhetoric of exact claims.

## What verification cannot reach — and the book knows it

Three gaps bound the whole enterprise, and to its credit the repository
states all three itself:

1. **Prose fidelity is unverified.** "One pin per load-bearing sentence" is
   a convention in comments; nothing checks the quoted sentences exist in
   the chapters. Chapters 29 and 30 — the synthesis and the failure
   analysis — have no pins at all. `method.md` says it plainly: "It does
   not certify prose."
2. **Everything rests on trusted inputs.** Every `observe(attester, record,
   value, scope)` is an assertion somebody supplies. The entire anti-capture
   machinery proves a conditional: *if* attesters are independent and
   honest, *then* the walls hold. The red-team index names the attack with
   no wall — three colluding attesters complete a record exactly as three
   honest ones do — and pins it TRUE on purpose.
3. **No liveness.** The audit's central open finding: every duty is a leaf.
   No rule proves a reader received anything, acted, or completed a remedy.
   The formalism can prove the state *owes* Nell a meal; it cannot model
   the meal arriving. Irene Grootboom died in her shack eight years after
   winning, and the book cites this against its own remedy.

Add the two disclosures in the opening note — the engine's maintainer is the
author, and the prose is AI-drafted — and the assurance picture is: a
maximally rigorous self-consistency instrument, conditional on an
operational layer (Book 2) that does not yet exist. Chapter 30 concedes the
practical question outright: fiscal feasibility "is a question this book
cannot answer." The failure modes most likely to kill this design in the
world are acknowledged precisely by being placed out of scope.

## The prose

The writing is better than the project needs it to be. The austere derived
register ("The record holds one entry about Nell: Nell was born") and the
first-person Argument sections with falsification conditions and named
cost-bearers are a real discipline, not decoration — the chapters fairly
cite evidence that helps the opposing alternative, and the part-openers
(Grootboom, the Dutch benefits scandal, ADM Jabalpur, the Bihar undertrials)
are the best narrative writing in the book. The legacy `manifesto.md` in the
repo root is the useful control: fiery pamphlet prose, abandoned. Whoever
revised this into Book 1 made the right trade.

The costs of that trade are real: formulaic repetition across 97k words
("concludes nothing", "is outside it", "follows from personhood alone"), a
concept load that assumes technical-adjacent attention from a "serious
non-specialist" reader, and a uniform machined evenness that is the current
tell of AI drafting. The book refuses to humanise its test-case people on
principle, and pays for it in narrative grip — Santoshi Kumari's death opens
the book, is deliberately left unresolved, and never returns with force.

## Ratings

- As an executable constitution and verification methodology: **9/10** —
  the fail-closed layering, counterfactual bases, and stratification
  firewall are original and real. Docked for the quantity theater in the
  headline count and the unverified prose-to-formal link.
- As a software project: **7/10** — excellent core, fraying edges: stale
  toolchain trio, advisory engine pin, the missing advisories gate, and a
  verify loop too slow for the workflow it mandates.
- As a book for the general reader it names: **7/10** — rigorous, honest,
  often elegant; repetitive, dense, and emotionally flat by design. The
  part-openers prove the author can write the other register when the
  record allows it.
- As a design for an operable society: **unratable, and the repo says so.**
  Every guarantee is conditional on trusted records and an unwritten Book
  2. The strongest thing this project proves is that it knows exactly what
  it has not proven — which puts it ahead of nearly every constitutional
  text ever ratified.

The line I keep coming back to is from the constitution's own history
commentary: "Until this block that sentence was false." A project that ships
its own corrections, names its unwalled attacks, and pins its known defects
to keep them reproducing is doing something no amount of green CI badges
imitates. Watch the two unenforced pins in the tooling (`engine.pin`,
advisories) the way the book would tell you to: a gate that reports but does
not stop is, in this design's own vocabulary, not a wall.
