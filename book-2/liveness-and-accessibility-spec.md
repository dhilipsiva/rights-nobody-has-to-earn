<!-- SPDX-License-Identifier: CC-BY-4.0 -->

# Book 2 Reference Architecture: Cryptographic Record Integrity, External Time-Anchoring, and Liveness Assurance

*Workstream 6 deliverable under the 2026-12-04 society-design upgrade ruling
(`book-1/appendix/decisions/society-design-9.5-decision.md`). Closes the four
`hidden-liveness-assumption` open findings in `book-1/source/adversarial-audit.md`
at the operational layer without moving clocks, signatures, or external
delivery proofs into Book 1's Horn-clause constitution.*

## 1. Boundary with Book 1

Book 1's formal source (`book-1/source/constitution.nibli`) evaluates legal
consequences over supplied records with zero numeric literals and no internal
clock. Every duty (`obliged`) is deliberately a leaf so a recorded obligation
never masquerades as proof of performance. Book 2 supplies the operational
machinery that turns those leaf duties into verifiable, tamper-evident world
events.

## 2. `nibli-db` Signed Operation Log & Verifiable Witnesses

Every operational record admitted into a live constitutional projection runs
over `nibli-db` (DB1 signed operations + DB2 replicated Git transport):

1. **Keyed, role-scoped signatures:** Each operational writer (`$source`,
   `$evidence`, `$review`, `$reader`, `$alternate`, `Chronicle`,
   `TemporalReview`) signs its own `observe` / `authorized` / `challenge`
   operations with hardware-backed role keys bound to a current appointment
   certificate. Unsigned operations are rejected at ingestion before reaching
   the Nibli reasoner.
2. **Append-only Merkle/Git commit lineage:** Every transaction appends to a
   content-addressed commit chain replicated across independent institutional
   mirrors (audit body `FSBOD_19`, Constitutional Court `FSBOD_18`, and public
   read-only mirrors). Deletion or silent backdating breaks parent hashes and
   triggers an immediate integrity alert.
3. **Recipient-side cryptographic receipt confirmation:** Floor delivery
   witnesses (Chapter 4), hearing clerks, and compensation settlement rails
   emit signed recipient-confirmed or independently witnessed arrival receipts
   carrying the exact case/claim ID, closing the *Public administration* and
   *Consumer and civil justice* `hidden-liveness-assumption` findings in live
   deployments.

## 3. External Time-Anchoring & Custody-Period Liveness

Because Book 1 carries no internal clock:

1. **Dual independent time services (`Chronicle` and `TemporalReview`):**
   Both time witnesses anchor each epoch transition (`succeed($epoch,
   TerminalTransition)`) and each custody-period start/close window to an
   independently verifiable RFC 3161 / public transparency log timestamp.
2. **Automated pre-close renewal alerts (Option 2A):** Operational schedulers
   monitor every active `ActiveCustody` window and emit pre-close escalation
   notices to `FSBOD_17` well ahead of period close; if `FSBOD_17` fails to
   act before the statutory pre-close warning threshold, independent monitors
   certify `CustodyReviewNonresponseScope`, activating `FSBOD_25`'s formal
   `IssueOrRefusePreCloseCustodyRenewal` authority before authority lapses.
3. **Supply, stock, and procurement telemetry:** Operational treasury and
   provision ledgers (`FSBOD_07`, `CommonTier`) publish live regional stock
   and procurement lead-time feeds consumed by the Book 2 macro-fiscal
   simulator (`book-2/simulators/macro_fiscal_sim.py`) and audited by
   `FSBOD_19`, closing the *Infrastructure and continuity* open finding.

## 4. Human Accessibility & Lived-Experience Validation Protocol

To replace the withdrawn automated-only screen-reader check flagged by the
*Disability and accessibility* lens in `book-1/source/adversarial-audit.md`,
Book 2 requires before any production municipal or public deployment:

1. **Task-based usability sessions** with blind and low-vision screen-reader
   users (NVDA, VoiceOver, Orca), keyboard-only and switch-access users, deaf
   and hard-of-hearing users, and cognitive-accessibility participants across
   both the plain-language reader (`ui/`) and actual claim-filing / challenge-
   intake workflows.
2. **Non-digital parity audit:** Live walkthrough of paper, phone, and
   in-person assisted filing routes verifying identical standing, receipt
   issuance, and alternate-office escalation with zero device requirement
   (Article 9 / Chapter 10).
3. **Public defect publication:** All failed accessibility tasks are logged as
   public remediation defects under `FSBOD_19` with verified re-test signoff
   by affected participants rather than solely by automated DOM linters.
