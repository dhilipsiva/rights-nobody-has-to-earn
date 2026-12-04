#!/usr/bin/env python3
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Book 2 multi-agent collusion, audit, and procedural latency simulator (Workstream 6).

Tests the strategic behaviours at scale that book-1/appendix/maps/red-team-index.md
explicitly notes Nibli cannot verify:
1. Three-attester collusion detection under sortition citizen-panel audit vs.
   un-audited multi-attester signoff.
2. Bulk rubber-stamping under caseload spikes and automatic D6 single-actor
   suspension upon certified systematic defects.
3. Whistleblower-shield adjudication latency and alternate-office escalation
   (FSBOD_25) when primary ShieldConnectionReviewers stall.
"""
from __future__ import annotations

import argparse
import json
import random
from dataclasses import asdict, dataclass


@dataclass
class CollusionTrialResult:
    regime: str
    total_adverse_cases: int
    colluded_attempts: int
    colluded_undetected: int
    detection_rate: float
    audit_suspensions_triggered: int
    mean_latency_days: float
    p95_latency_days: float
    stalled_shield_escalations: int


def run_collusion_and_latency(
    *,
    seed: int = 20261204,
    cases: int = 1000,
    collusion_rate: float = 0.08,
    sortition_audit_rate: float = 0.12,
    sortition_catch_prob: float = 0.88,
    reviewer_stall_prob: float = 0.10,
    alternate_escalation_enabled: bool = True,
    d6_suspension_threshold: int = 3,
    regime: str = "workstream-1-and-5-hardened",
) -> CollusionTrialResult:
    rng = random.Random(seed)
    colluded_attempts = 0
    colluded_undetected = 0
    detected_by_office: dict[int, int] = {}
    suspended_offices: set[int] = set()
    suspensions_triggered = 0
    latencies: list[float] = []
    escalations = 0

    for idx in range(cases):
        office = idx % 10
        is_colluded = rng.random() < collusion_rate
        if is_colluded:
            colluded_attempts += 1

        # Base processing latency: faster when office is not suspended on D6,
        # full multi-role review when suspended.
        base_days = rng.uniform(1.5, 4.5) if office not in suspended_offices else rng.uniform(5.0, 10.0)

        # Simulate reviewer stall and certified nonresponse escalation.
        if rng.random() < reviewer_stall_prob:
            if alternate_escalation_enabled:
                escalations += 1
                base_days += rng.uniform(2.0, 5.0)
            else:
                base_days += rng.uniform(35.0, 90.0)
        latencies.append(base_days)

        if is_colluded:
            audited = (office in suspended_offices) or (rng.random() < sortition_audit_rate)
            caught = audited and (rng.random() < sortition_catch_prob)
            if caught:
                detected_by_office[office] = detected_by_office.get(office, 0) + 1
                if (
                    office not in suspended_offices
                    and detected_by_office[office] >= d6_suspension_threshold
                ):
                    suspended_offices.add(office)
                    suspensions_triggered += 1
            else:
                colluded_undetected += 1

    latencies.sort()
    p95 = latencies[int(0.95 * (len(latencies) - 1))]
    mean_lat = sum(latencies) / len(latencies)
    det_rate = (
        1.0 - (colluded_undetected / colluded_attempts) if colluded_attempts else 1.0
    )
    return CollusionTrialResult(
        regime=regime,
        total_adverse_cases=cases,
        colluded_attempts=colluded_attempts,
        colluded_undetected=colluded_undetected,
        detection_rate=round(det_rate, 4),
        audit_suspensions_triggered=suspensions_triggered,
        mean_latency_days=round(mean_lat, 2),
        p95_latency_days=round(p95, 2),
        stalled_shield_escalations=escalations,
    )


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--json", action="store_true", help="Print JSON output")
    args = parser.parse_args()
    results = [
        run_collusion_and_latency(
            regime="baseline-no-sortition-no-escalation",
            sortition_audit_rate=0.0,
            alternate_escalation_enabled=False,
        ),
        run_collusion_and_latency(
            regime="workstream-1-and-5-hardened",
            sortition_audit_rate=0.15,
            sortition_catch_prob=0.90,
            alternate_escalation_enabled=True,
            d6_suspension_threshold=2,
        ),
    ]
    if args.json:
        print(json.dumps([asdict(r) for r in results], indent=2))
        return 0
    for r in results:
        print(
            f"{r.regime:38s} det={r.detection_rate:.3f} "
            f"susp={r.audit_suspensions_triggered} "
            f"mean_lat={r.mean_latency_days:5.2f}d "
            f"p95_lat={r.p95_latency_days:5.2f}d "
            f"esc={r.stalled_shield_escalations}"
        )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
