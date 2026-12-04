#!/usr/bin/env python3
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Unit tests for Book 2 Workstream 6 simulators."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "book-2" / "simulators"))

import collusion_latency_sim  # noqa: E402
import macro_fiscal_sim  # noqa: E402


class Book2SimulatorTests(unittest.TestCase):
    def test_baseline_and_shock_scenarios_remain_solvent_with_ring_fenced_fund(self):
        results = {sc.name: macro_fiscal_sim.simulate(sc) for sc in macro_fiscal_sim.DEFAULT_SCENARIOS}
        self.assertTrue(results["baseline-steady-state"]["summary"]["solvent"])
        self.assertTrue(results["severe-gdp-and-sovereign-spread-shock"]["summary"]["solvent"])
        self.assertTrue(
            results["open-presence-inflow-plus-recession-with-burden-sharing"]["summary"]["solvent"]
        )
        # Extreme unmitigated stress must honestly show strain (non-trivial carry-forward or insolvency).
        extreme = results["unmitigated-extreme-compound-shock-stress"]["summary"]
        self.assertFalse(extreme["solvent"])

    def test_sortition_audit_and_alternate_escalation_improve_detection_and_latency(self):
        baseline = collusion_latency_sim.run_collusion_and_latency(
            regime="baseline",
            sortition_audit_rate=0.0,
            alternate_escalation_enabled=False,
        )
        hardened = collusion_latency_sim.run_collusion_and_latency(
            regime="hardened",
            sortition_audit_rate=0.15,
            sortition_catch_prob=0.90,
            alternate_escalation_enabled=True,
            d6_suspension_threshold=2,
        )
        self.assertEqual(baseline.detection_rate, 0.0)
        self.assertGreater(hardened.detection_rate, 0.25)
        self.assertGreater(hardened.audit_suspensions_triggered, 0)
        self.assertLess(hardened.p95_latency_days, baseline.p95_latency_days * 0.25)
        self.assertGreater(hardened.stalled_shield_escalations, 0)


if __name__ == "__main__":
    unittest.main()
