<!-- SPDX-License-Identifier: CC-BY-4.0 -->

# Red-team index: gaming the composed design

One entry per named strategic behaviour, under the author-directed TODO item.
Each says who gains, what they must know and coordinate, who pays the cost that
does not appear on the ledger, how it is detected or challenged, and whether the
design's answer creates a new veto, surveillance system or score. Where a legal
wall exists the entry names the executable case that tests it. **Where Nibli
cannot test the behaviour, the entry says so instead of implying a wall.**

The division is the assurance portfolio's: Nibli tests legal walls over supplied
records. Behaviour and scale belong to quantitative models, games and
simulations, empirical evidence and Book 2 operations — none of which is built.
Assume neither universal selfishness nor universal altruism; every entry below
describes what the rules do, not what people do.

## Tested legal walls

**Capture — one actor in every seat.** *Gains:* whoever controls the body being
reviewed. *Needs:* control of appointments, not information. *Hidden cost:* the
person the record is about, who now has no independent route. *Detected:* not
detected — refused, at the point of completion. Every family requires three
mutually distinct attesters, none of them the acting body, plus a challenge
reader and an independent alternate distinct from each other and from all three.
*Case:* `tests/pins/red-team/total-capture-one-actor-every-seat`, which puts one
actor in all six seats and completes nothing. *New veto, surveillance or score:*
none — the requirement is on the supplied credentials, not on watching anybody.
*Limit:* this refuses the arrangement in the record. It does not establish that
any real body is independent.

**Patronage — one source controlling appointments.** *Gains:* the appointing
source. *Needs:* control of a nomination route. *Hidden cost:* everyone the
appointed body reviews. *Detected:* the appointment anti-capture idiom — divided
sources, staggered nonrenewable mandates, cause-only removal, majority control
by one government, chamber, coalition, profession or source as a legal
incompatibility. *Cases:* the state-form appointment family and
`tests/pins/stress/captured-appointments`. *New veto, surveillance or score:*
none. *Limit:* divided sources do not by themselves prove capture is absent, and
the ruling says so.

**Bribery — paying for a decision.** *Gains:* the payer. *Needs:* a payment and
a willing office. *Hidden cost:* whoever the decision was supposed to serve.
*Detected:* the integrity family's money-and-influence record — payer kind,
instrument kind, recipient kind, with the controlling payer attested where the
nominal one is controlled — withholding public answerability for the office or
candidacy. *New veto, surveillance or score:* none on the person; the record is
actor-side and reaches answerability only. *Limit:* Nibli authenticates no
payment.

**Rent-seeking through licensing.** *Gains:* incumbents. *Needs:* a licensing
power and a plausible risk story. *Hidden cost:* everyone excluded from the
occupation and everyone who pays the resulting price. *Detected:* mandatory
licensing requires evidenced serious safety, fiduciary or core-public-function
risk, accessible alternative proof, portability, review, expiry discipline and
anti-cartel safeguards. *Cases:* the economic licensing card, `FS-POW-061`.
*New veto, surveillance or score:* none.

**Regulatory arbitrage — move the act.** *Gains:* whoever is refused here.
*Needs:* another jurisdiction or a friendly affiliate. *Hidden cost:* the people
in whichever place has the weaker rule. *Detected:* every record rejoins its own
jurisdiction, and the no-evasion rule generalises across trade, procurement,
affiliates, supply chains, flags, arbitration forums and exported enforcement.
*Cases:* the mobility family's external no-evasion cases; the ecological
no-evasion rule. *Limit:* effective control is the stated test, and no rule
observes where anything actually happened.

**Strategic withholding — never answer.** *Gains:* the reader who would have to
act. *Needs:* nothing at all, which is what makes it the cheapest attack here.
*Hidden cost:* the requester, who waits. *Detected:* a certified reader
nonresponse is a positive finding that moves the duty to an independent
alternate; silence itself still proves nothing either way. Every completion
admitting a challenge reader carries an alternate behind them, checked across
families. *Cases:* each family's `request-and-certified-nonresponse`. *New
veto:* the opposite — this exists to remove one.

**Misreporting — attest a convenient value.** *Gains:* whoever wants the record
to say something else. *Needs:* one attester. *Hidden cost:* the record's
subject. *Detected:* two attesters disagreeing about a single-valued scope raise
a record ambiguity and nothing completes, so a reader cannot pick whichever
value would work. *Cases:* each family's `conflicting-*` cases. *Limit:* this
catches disagreement, not agreement — see collusion.

**Burden-shifting between domains.** *Gains:* whoever was refused in one place.
*Needs:* an authorization of the right shape elsewhere. *Hidden cost:* the
person the second domain's rules were protecting. *Detected:* every dependent
record rejoins the exact authorization it names — subject, domain, purpose,
version, period, jurisdiction, scope, end — rather than any authorization of the
right shape. *Case:* `tests/pins/red-team/burden-shifting-between-families`,
plus each family's `wrong-*` cases. *New veto, surveillance or score:* none.

**Goodhart — optimise the measure.** *Gains:* whoever is measured. *Needs:* a
measure. *Hidden cost:* whatever the measure displaced. *Detected:* there is no
measure. No enacted line carries a numeric literal and no relation aggregates,
scores or ranks, checked by `floor_vector_tests`. *Limit:* this is a property of
the current rule text, not an impossibility; a new relation name routes around a
name-based check.

**Calling a choice a shortage.** *Gains:* whoever did not procure. *Needs:* the
word. *Hidden cost:* whoever goes without. *Detected:* seven refused grounds
named — budget choice, price exclusion, administrative delay, artificial
withholding, monopoly, provider failure, refusal to procure — each with its own
case, each withholding the finding it targets and owing back what was withheld.
*Cases:* `tests/pins/scarcity/priority/not-a-shortage-*`.

## Stress tests — 2026-09-24

Item 45 of the revision tracker pins six scenarios the outside revision plan
named, each in `tests/pins/stress/`. Each case states what the design does and
where it stops; a `:defect` pin marks each confirmed gap, and each gap has its
own tracker item (67–72) under the resolve-before-defending rule.

**Captured appointments — two nominally separate selectors, one coalition.**
*Gains:* the coalition. *Needs:* three attesters willing to certify that no
source holds majority control. *Hidden cost:* everyone the appointed body
reviews. *Detected:* one attester's refusal to certify withholds the selection;
after certification, a contrary record by one of its own attesters, or an
independently reviewed appointment-control finding naming the controller,
withholds it (item 67), and a fallback for the same seat is owed its end.
*Case:* `tests/pins/stress/captured-appointments`. *New veto, surveillance or
score:* none.

**An election that cannot be held.** *Gains:* whoever holds office when the
election falls due. *Needs:* a real hazard. *Hidden cost:* the electorate.
*Detected:* a declaration used to delay the election or extend a mandate is
withdrawn with every measure resting on it, and the caretaker holds no
confidence mandate. An independent term-end certification now obliges the
electoral body to hold the election at the first lawful opportunity and lets the
outgoing chamber sit only under caretaker limits until its successor meets; an
impossibility finding from outside the chamber and the executive obliges the
Court's prompt review, and a certified failure to hold a possible election
obliges the Court to order it (item 68). *Case:*
`tests/pins/stress/election-cannot-be-held`.

**Manipulated urgency in a scarcity allocation.** *Gains:* the claimant whose
urgency decides the allocation. *Needs:* an attester's credential for the
allocation record. *Hidden cost:* the other claimant. *Detected:* one honest
attester who records a different mitigation key makes the record ambiguous and
the allocation falls; a challenge with the requester's own evidence obliges the
reader to weigh it. A compared claimant may not attest or manage the allocation,
nor attest a defect finding against it (item 69). *Case:*
`tests/pins/stress/manipulated-urgency`.

**Agency and contractor blaming each other.** *Gains:* both, by delay. *Needs:*
a dispute. *Hidden cost:* the person waiting. *Detected:* not needed — the debt,
the common tier's backstop and the region's duty read personhood and presence,
not fault, and split blame moves no continuity because the backstop never
depended on it. Continuity passes only to a publicly answerable tier, and a
delivery witness is held apart from the State, the common tier and the person's
recorded region and locality as well as from the provider (item 70). *Case:*
`tests/pins/stress/agency-and-contractor-blame`.

**An amendment blocked by an expansive reading of the core.** *Gains:* whoever
holds the effect reviewer's seat. *Needs:* that seat. *Hidden cost:* the
proponent and everyone the amendment would protect, for as long as the final
review takes. *Detected:* an unreasoned contrary reading withholds certification
only as a missing review would and makes the record neither ambiguous nor
refused; a reading refuses only when it names the corridor provision, the
candidate change and its reasons. Anyone's challenge obliges the independent
final compatibility review to decide, and its finding of compatibility certifies
the candidate and answers a reasoned refusal, while an animal-core breach still
blocks it (item 71). *Case:* `tests/pins/stress/core-read-expansively`, with
the generated `amendment-enactment` cases.

**A person nobody has recorded.** *Gains:* nobody; this is the design's own
blind spot. *Hidden cost:* the person, until somebody who saw them writes.
*Detected:* a first-contact entry, or a report that nobody is acting for the
person, written by whoever saw them, gives standing, every debt, the advocate's
and the alternate's duties, with serve-first and no enrolment; the initiation
appointment completes only for somebody such an encounter has reached (item
72). *Residual:* a person nobody has seen appears in no record, and no rule
over supplied records can discover them. *Case:*
`tests/pins/stress/never-recorded-person`.

## The wall that is not there

**Collusion — attesters who agree.** *Gains:* all of them. *Needs:* three named
writers willing to sign the same falsehood, plus a reader and an alternate who
do not object. *Hidden cost:* the record's subject, entirely. *Detected:* **not
detected.** Collusion and honest agreement are the same shape, and nothing here
authenticates a witness or checks that attested evidence is true, so a
restriction founded on three matching lies completes exactly as one founded on
three matching truths. *Case:* `tests/pins/red-team/collusion-three-attesters-who-agree`
pins that outcome TRUE deliberately, so the boundary is executable rather than
only written down.

What the design does instead is raise the price: three distinct named writers, a
reader, an independent alternate, published reasons and a challenge route, all
attributable to somebody. That is a cost, not a barrier, and detection is
external. Every contract card that says "these are conditions on supplied
credentials, not proof of independence in practice" is saying this.

**An accusation nobody signed.** *Gains:* whoever writes it. *Needs:* one line.
*Hidden cost:* any target of an unsigned entry, if a rule acted on it alone.
*Detected:* **blocked on its own; nine rules read raw harm/capture entries inside
independently reviewed or court-adjudicated gates.** The raw harm relations name
the alleged offender and the person harmed, never the writer. Nine rules read
`capture`, `injure`, or `rotten`, censused by
`floor_vector_tests::an_unsigned_accusation_reaches_exactly_the_measured_set`
and asserted by membership so the set cannot grow unnoticed. Raw `deceive`,
`attack`, and `cruel` have **zero readers**: an unsigned `deceive` entry no
longer strips a whistleblower's shield (which reads `~false($w, $incident)`,
requiring an attributable, independently reviewed `CredibilityFinding` with
`CredibilityGroundDeceit`), and constitutional recognition (`reward`) is retired
with zero rules minting or reading it. Every remaining reader of `injure` or
`capture` sits behind an independent court judgment, cited case, or two-reviewer
examination. *Case:* `tests/pins/red-team/an-accusation-nobody-signed` pins that
raw `deceive`, `attack`, and `cruel` neither defeat Torvi's shield, nor mint
`reward`, nor derive `severe`, `false`, or `prisoner`, while Torvi keeps
personhood, the floor debt, and liberty throughout.

**Both conviction routes reading `injure` sit behind the T3 court gate.**
`prisoner` reads an `injure` entry inside both Article 6 routes, surrounded by a
Court judgment, a cited case, a recorded conviction, twelve independently
witnessed observations, an active custody authorisation, case merits, and four
negative guards. The two routes differ only in how they answer the shield: route
1 requires `~defend($offender, $case)` (absent or post-charge disclosure), and
route 2 requires two independently qualified `ShieldConnectionReviewer`s to find
this prosecution unrelated to the disclosure, with certified nonresponse
escalating to the predeclared alternate panel (`FSBOD_25`) and separate
court-reviewed non-punitive protective restraints remaining reachable on their
own grounds. Controlling records:
`book-1/appendix/decisions/shield-scope-decision.md` and
`book-1/appendix/decisions/society-design-9.5-decision.md`.

**What still remains outside the record:** raw harm entries still carry no author
field, so an unsigned `injure` entry still supplies one premise once a court
judgment, cited case, and full merits record are independently attested, and
collusion among reviewers remains outside what Nibli can verify. The entry is
visible, names the person it is about, and sits where it can be disputed before
any adverse consequence can complete.

## Outside what Nibli can test

These are behaviours at scale, and no rule over supplied records reaches them.
They are recorded so the absence is deliberate rather than an oversight.

**Adverse selection** and **moral hazard** need a population responding to an
incentive over time. **Free-riding** needs a contribution decision the design
deliberately does not record — it demands nothing of the recipient, which is the
thesis, and the cost of that choice is exactly that free-riding is unobservable
here. **Black markets** need prices and quantities; the design's answer to
exclusion by price is the false-scarcity finding, which addresses the public
actor's account of a shortage, not the market that forms around it.
**Collusion's detection**, above, is the same kind of gap.

Quantitative models, games and simulations, empirical evidence and operational
assurance are the assigned routes for all of these. None is built. No claim
about any of them may be made from a green verifier.
