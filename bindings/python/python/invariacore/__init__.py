from __future__ import annotations
from types import SimpleNamespace
from invariacore import _core
from invariacore._core import (
    aci_update,
    arrhenius_ctd,
    betz_residual,
    check_seven_si,
    cpg_step,
    decouple_macro_seasonality,
    diffuse_common_mode,
    emit_lean4,
    emit_smt2,
    fdia_step,
    id_recycling_step,
    inject_apt_drift,
    inject_fdia_step,
    inject_resonance,
    macro_cash_witness,
    mule_guard_step,
    nash_update,
    project_health_monotonic,
    sheaf_energy,
    solve_minimax_nash,
    tripartite_sheaf_obstruction,
    unique_id_entropy,
    yaw_invariant,
    sheaf_schrodinger_localize,
    fit_theil_sen_edge,
    l1_sheaf_energy,
    conformal_rank_pvalue,
    RankEProcess,
)
from invariacore.engine import DiagnosisReport, WhiteBoxCyberSEM

from importlib.metadata import PackageNotFoundError, version as _pkg_version
try:
    __version__ = _pkg_version("invariacore")
except PackageNotFoundError:
    __version__ = "0.2.2"

physics = SimpleNamespace(
    arrhenius_ctd=arrhenius_ctd,
    betz_residual=betz_residual,
    yaw_invariant=yaw_invariant,
    project_health_monotonic=project_health_monotonic,
    fdia_step=fdia_step,
    cpg_step=cpg_step,
    check_seven_si=check_seven_si,
    sheaf_energy=sheaf_energy,
)

finance = SimpleNamespace(
    mule_guard_step=mule_guard_step,
    macro_cash_witness=macro_cash_witness,
    sheaf_energy=sheaf_energy,
    aci_update=aci_update,
    nash_update=nash_update,
)

audit = SimpleNamespace(
    id_recycling_step=id_recycling_step,
    unique_id_entropy=unique_id_entropy,
    sheaf_energy=sheaf_energy,
    aci_update=aci_update,
    nash_update=nash_update,
)

RedTeamInjector = SimpleNamespace(
    inject_fdia_step=inject_fdia_step,
    inject_apt_drift=inject_apt_drift,
    inject_resonance=inject_resonance,
)

__all__ = [
    "__version__",
    "DiagnosisReport",
    "WhiteBoxCyberSEM",
    "RedTeamInjector",
    "physics",
    "finance",
    "audit",
    "aci_update",
    "arrhenius_ctd",
    "betz_residual",
    "check_seven_si",
    "cpg_step",
    "diffuse_common_mode",
    "fdia_step",
    "id_recycling_step",
    "inject_apt_drift",
    "inject_fdia_step",
    "inject_resonance",
    "macro_cash_witness",
    "mule_guard_step",
    "nash_update",
    "project_health_monotonic",
    "sheaf_energy",
    "unique_id_entropy",
    "yaw_invariant",
    "solve_minimax_nash",
    "decouple_macro_seasonality",
    "tripartite_sheaf_obstruction",
    "emit_smt2",
    "emit_lean4",
    "sheaf_schrodinger_localize",
    "fit_theil_sen_edge",
    "l1_sheaf_energy",
    "conformal_rank_pvalue",
    "RankEProcess",
]
