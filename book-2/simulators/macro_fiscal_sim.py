#!/usr/bin/env python3
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Book 2 macro-fiscal and open-presence simulator (Workstream 6).

Models the unconditional nine-item floor (Option 4A: everyone present from day
one) under realistic macroeconomic shocks, demographic aging, sovereign-credit
spread stress, and sudden cross-border inflow shocks. Outputs exact fiscal
envelopes, Floor Continuity Fund reserve sizing, carry-forward remediation
dynamics under a Certified Macroeconomic-Shock Provisioning Order, and
long-run solvency trajectories.

This is a Book 2 quantitative assurance tool; Book 1's formal constitution
deliberately carries zero numeric literals and imports no Book 2 model.
"""
from __future__ import annotations

import argparse
import json
from dataclasses import asdict, dataclass


@dataclass(frozen=True)
class Scenario:
    name: str
    years: int
    initial_gdp: float  # real index = 100.0
    baseline_growth: float
    tax_capacity_share: float  # baseline public revenue / GDP
    floor_share_of_gdp: float  # baseline full 9-item floor cost / GDP
    survival_floor_fraction: float  # share of floor that is survival-critical
    initial_reserve_gdp: float  # Floor Continuity Fund reserve / GDP
    initial_debt_gdp: float  # above-floor capital debt / GDP
    base_interest_rate: float
    shock_start_year: int | None = None
    shock_duration: int = 0
    gdp_shock_drop: float = 0.0  # fractional GDP shock per shock year
    inflow_population_bump: float = 0.0  # fractional jump in present population
    aging_cost_drift_per_year: float = 0.0005  # +0.05% GDP/yr health/care drift
    emergency_revenue_boost: float = 0.035  # +3.5% GDP progressive shock levy
    spread_bps_during_shock: float = 0.025  # +250 bps sovereign spread on above-floor debt
    interstate_burden_share: float = 0.0  # fraction of sudden inflow covered by treaties


@dataclass
class YearSnapshot:
    year: int
    gdp: float
    population_index: float
    revenue: float
    full_floor_cost: float
    survival_floor_cost: float
    floor_delivered: float
    deferred_remediation_added: float
    carry_forward_debt: float
    reserve_balance: float
    above_floor_debt_gdp: float
    macro_shock_order_active: bool


def simulate(scenario: Scenario) -> dict:
    gdp = scenario.initial_gdp
    pop = 1.0
    reserve = scenario.initial_reserve_gdp * gdp
    above_floor_debt = scenario.initial_debt_gdp * gdp
    carry_forward = 0.0
    floor_per_capita_base = scenario.floor_share_of_gdp * scenario.initial_gdp
    snapshots: list[YearSnapshot] = []
    min_reserve_gdp = reserve / gdp
    max_debt_gdp = above_floor_debt / gdp
    max_carry_forward_gdp = 0.0
    survival_shortfall_years = 0
    shock_order_years = 0

    for year in range(1, scenario.years + 1):
        in_shock = (
            scenario.shock_start_year is not None
            and scenario.shock_start_year <= year < scenario.shock_start_year + scenario.shock_duration
        )
        if in_shock:
            gdp *= 1.0 - scenario.gdp_shock_drop
            if year == scenario.shock_start_year:
                pop *= 1.0 + scenario.inflow_population_bump
        else:
            gdp *= 1.0 + scenario.baseline_growth

        # Full 9-item floor scales with present population + aging care drift.
        aging_factor = 1.0 + scenario.aging_cost_drift_per_year * (year - 1)
        gross_floor = floor_per_capita_base * pop * aging_factor
        inflow_share = max(0.0, (pop - 1.0) / pop)
        treaty_offset = gross_floor * inflow_share * scenario.interstate_burden_share
        full_floor = gross_floor - treaty_offset
        survival_floor = full_floor * scenario.survival_floor_fraction

        # Dedicated ring-fenced floor allocation + above-floor capacity.
        base_rev = gdp * scenario.tax_capacity_share
        # Ring-fenced floor revenue gets first claim up to floor + reserve rebuild.
        macro_order = False
        revenue = base_rev
        if in_shock and (base_rev + reserve) < full_floor + 0.05 * gdp:
            macro_order = True
            shock_order_years += 1
            revenue += gdp * scenario.emergency_revenue_boost

        # Available resources for the floor (first claim before above-floor debt).
        floor_budget = revenue + reserve
        if floor_budget >= full_floor:
            delivered = full_floor
            deferred = 0.0
            surplus_after_floor = revenue - full_floor
            if surplus_after_floor >= 0:
                # Pay down carry-forward remediation first, then top up reserve to 12% GDP target.
                repay_cf = min(carry_forward, surplus_after_floor * 0.5)
                carry_forward -= repay_cf
                rem = surplus_after_floor - repay_cf
                reserve_target = 0.12 * gdp
                to_reserve = min(max(0.0, reserve_target - reserve), rem * 0.4)
                reserve += to_reserve
                above_floor_surplus = rem - to_reserve
            else:
                draw = min(reserve, -surplus_after_floor)
                reserve -= draw
                above_floor_surplus = 0.0
        else:
            # Extreme stress: deliver survival-critical floor first; log any
            # non-survival gap as mandatory carry-forward remediation debt.
            macro_order = True
            delivered = min(floor_budget, full_floor)
            if delivered < survival_floor:
                survival_shortfall_years += 1
            deferred = full_floor - delivered
            carry_forward += deferred
            reserve = max(0.0, reserve - max(0.0, delivered - revenue))
            above_floor_surplus = 0.0

        # Above-floor capital debt evolves from separated above-floor capacity.
        rate = scenario.base_interest_rate + (scenario.spread_bps_during_shock if in_shock else 0.0)
        interest = above_floor_debt * rate
        above_floor_debt = max(0.0, above_floor_debt + interest - above_floor_surplus)

        debt_gdp = above_floor_debt / gdp
        reserve_gdp = reserve / gdp
        cf_gdp = carry_forward / gdp
        min_reserve_gdp = min(min_reserve_gdp, reserve_gdp)
        max_debt_gdp = max(max_debt_gdp, debt_gdp)
        max_carry_forward_gdp = max(max_carry_forward_gdp, cf_gdp)

        snapshots.append(
            YearSnapshot(
                year=year,
                gdp=round(gdp, 3),
                population_index=round(pop, 4),
                revenue=round(revenue, 3),
                full_floor_cost=round(full_floor, 3),
                survival_floor_cost=round(survival_floor, 3),
                floor_delivered=round(delivered, 3),
                deferred_remediation_added=round(deferred, 3),
                carry_forward_debt=round(carry_forward, 3),
                reserve_balance=round(reserve, 3),
                above_floor_debt_gdp=round(debt_gdp, 4),
                macro_shock_order_active=macro_order,
            )
        )

    return {
        "scenario": scenario.name,
        "summary": {
            "solvent": survival_shortfall_years == 0 and (carry_forward / gdp) < 0.01 and max_debt_gdp < 1.2,
            "survival_shortfall_years": survival_shortfall_years,
            "macro_shock_order_years": shock_order_years,
            "min_reserve_gdp": round(min_reserve_gdp, 4),
            "ending_reserve_gdp": round(reserve / gdp, 4),
            "max_carry_forward_gdp": round(max_carry_forward_gdp, 4),
            "ending_carry_forward_gdp": round(carry_forward / gdp, 4),
            "max_above_floor_debt_gdp": round(max_debt_gdp, 4),
            "ending_above_floor_debt_gdp": round(above_floor_debt / gdp, 4),
        },
        "snapshots": [asdict(s) for s in snapshots],
    }


DEFAULT_SCENARIOS: list[Scenario] = [
    Scenario(
        name="baseline-steady-state",
        years=20,
        initial_gdp=100.0,
        baseline_growth=0.022,
        tax_capacity_share=0.38,
        floor_share_of_gdp=0.26,
        survival_floor_fraction=0.62,
        initial_reserve_gdp=0.10,
        initial_debt_gdp=0.45,
        base_interest_rate=0.03,
    ),
    Scenario(
        name="severe-gdp-and-sovereign-spread-shock",
        years=20,
        initial_gdp=100.0,
        baseline_growth=0.022,
        tax_capacity_share=0.38,
        floor_share_of_gdp=0.26,
        survival_floor_fraction=0.62,
        initial_reserve_gdp=0.10,
        initial_debt_gdp=0.55,
        base_interest_rate=0.032,
        shock_start_year=4,
        shock_duration=3,
        gdp_shock_drop=0.055,
        spread_bps_during_shock=0.035,
    ),
    Scenario(
        name="open-presence-inflow-plus-recession-with-burden-sharing",
        years=20,
        initial_gdp=100.0,
        baseline_growth=0.024,
        tax_capacity_share=0.39,
        floor_share_of_gdp=0.26,
        survival_floor_fraction=0.62,
        initial_reserve_gdp=0.12,
        initial_debt_gdp=0.50,
        base_interest_rate=0.03,
        shock_start_year=3,
        shock_duration=3,
        gdp_shock_drop=0.04,
        inflow_population_bump=0.12,
        interstate_burden_share=0.35,
    ),
    Scenario(
        name="unmitigated-extreme-compound-shock-stress",
        years=20,
        initial_gdp=100.0,
        baseline_growth=0.015,
        tax_capacity_share=0.34,
        floor_share_of_gdp=0.28,
        survival_floor_fraction=0.62,
        initial_reserve_gdp=0.04,
        initial_debt_gdp=0.80,
        base_interest_rate=0.04,
        shock_start_year=2,
        shock_duration=4,
        gdp_shock_drop=0.07,
        inflow_population_bump=0.15,
        interstate_burden_share=0.0,
    ),
]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--json", action="store_true", help="Print full JSON report")
    args = parser.parse_args()
    results = [simulate(sc) for sc in DEFAULT_SCENARIOS]
    if args.json:
        print(json.dumps(results, indent=2))
        return 0
    for r in results:
        s = r["summary"]
        print(
            f"{r['scenario']:56s} solvent={str(s['solvent']):5s} "
            f"surv_shortfall={s['survival_shortfall_years']} "
            f"min_res={s['min_reserve_gdp']:.3f} "
            f"max_cf={s['max_carry_forward_gdp']:.3f} "
            f"end_debt={s['ending_above_floor_debt_gdp']:.3f}"
        )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
