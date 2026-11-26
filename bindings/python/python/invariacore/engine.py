from __future__ import annotations
from dataclasses import dataclass
from typing import Dict, List, Optional, Tuple
import numpy as np
from invariacore import _core


@dataclass
class DiagnosisReport:
    category: str  # "HEALTHY" | "WEATHER_DRIFT" | "PHYSICAL_FAULT" | "CYBER_ATTACK"
    score: float
    threshold: float
    confidence: float
    layer_residuals: Dict[str, float]
    compromised_nodes: List[int]


class WhiteBoxCyberSEM:
    """White-Box 6-Layer Cyber-Physical Invariant Engine (Zero-Attack Training)."""

    def __init__(
        self,
        edges: List[Tuple[int, int, float, float]],
        a_matrix: np.ndarray,
        sample_rate_hz: float = 1000.0,
        target_hz: float = 2.518,
        goertzel_window: int = 667,
        alpha: float = 0.01,
        gamma: float = 0.005,
        spectral_tau: float = 12.0,
    ) -> None:
        self.edges = edges
        self.a_matrix = np.asarray(a_matrix, dtype=np.float64)
        self.m_inv, self.n_sensors = self.a_matrix.shape
        self.sample_rate_hz = sample_rate_hz
        self.target_hz = target_hz
        self.goertzel_window = goertzel_window
        self.alpha = alpha
        self.gamma = gamma
        self.spectral_tau = spectral_tau
        self._cal_scores: List[float] = []
        self._node_thr = 1.0
        self._sensor_thr = 1.0
        self._weather_thr = 1.0

    def _eval_layers(self, X: np.ndarray, hf_signal: Optional[np.ndarray] = None):
        X = np.asarray(X, dtype=np.float64)
        rows = X.tolist()
        si_res = _core.check_seven_si(
            self.a_matrix.ravel().tolist(), self.m_inv, self.n_sensors, rows, self._sensor_thr
        )
        sheaf_res = [
            _core.sheaf_energy(self.n_sensors, self.edges, r, self._node_thr) for r in rows
        ]
        if hf_signal is not None:
            hf = np.asarray(hf_signal, dtype=np.float64).tolist()
            cpg_res = _core.cpg_step(hf, [0.0] * len(hf), self.sample_rate_hz, self.target_hz, self.goertzel_window)
            spec_ratios = [c[0] for c in cpg_res]
        else:
            spec_ratios = [0.0] * len(rows)
        return si_res, sheaf_res, spec_ratios

    def fit(self, X_healthy: np.ndarray, hf_healthy: Optional[np.ndarray] = None) -> "WhiteBoxCyberSEM":
        si_res, sheaf_res, spec_ratios = self._eval_layers(X_healthy, hf_healthy)
        si_norms = np.array([r[0] for r in si_res])
        sheaf_e = np.array([r[0] for r in sheaf_res])
        common_m = np.array([r[1] for r in sheaf_res])

        self._sensor_thr = float(np.quantile(si_norms, 0.99) + 1e-6)
        self._node_thr = float(np.quantile(np.sqrt(sheaf_e), 0.99) + 1e-6)
        self._weather_thr = float(np.quantile(common_m, 0.99) + 1e-6)

        scores = (si_norms / self._sensor_thr) + (np.sqrt(sheaf_e) / self._node_thr) + (
            np.array(spec_ratios) / self.spectral_tau
        )
        self._cal_scores = scores.tolist()
        return self

    def predict_score(self, X: np.ndarray, hf_signal: Optional[np.ndarray] = None) -> np.ndarray:
        si_res, sheaf_res, spec_ratios = self._eval_layers(X, hf_signal)
        return np.asarray(
            [(si[0] / self._sensor_thr) + (np.sqrt(sh[0]) / self._node_thr) + (sp / self.spectral_tau)
             for si, sh, sp in zip(si_res, sheaf_res, spec_ratios)],
            dtype=np.float64,
        )

    def predict(self, X: np.ndarray, hf_signal: Optional[np.ndarray] = None) -> np.ndarray:
        return np.array([1 if r.category in ("CYBER_ATTACK", "PHYSICAL_FAULT") else 0 for r in self.diagnose(X, hf_signal)], dtype=np.int32)

    def diagnose(self, X: np.ndarray, hf_signal: Optional[np.ndarray] = None) -> List[DiagnosisReport]:
        si_res, sheaf_res, spec_ratios = self._eval_layers(X, hf_signal)
        reports: List[DiagnosisReport] = []
        for si, sh, sp in zip(si_res, sheaf_res, spec_ratios):
            si_norm, max_drift, bad_s = si
            sheaf_e, common_shift, bad_n = sh
            score = (si_norm / self._sensor_thr) + (np.sqrt(sheaf_e) / self._node_thr) + (sp / self.spectral_tau)
            is_alert, thr, conf = _core.aci_update(self.alpha, self.gamma, self._cal_scores, float(score))
            comp = sorted(set(bad_s) | set(bad_n))
            if not is_alert:
                cat = "WEATHER_DRIFT" if common_shift > self._weather_thr else "HEALTHY"
            elif sp > self.spectral_tau or len(comp) > 0:
                cat = "CYBER_ATTACK"
            else:
                cat = "PHYSICAL_FAULT"
            reports.append(DiagnosisReport(
                category=cat, score=float(score), threshold=float(thr), confidence=float(conf),
                layer_residuals={
                    "seven_si_residual": float(si_norm), "seven_si_drift": float(max_drift),
                    "sheaf_dirichlet_energy": float(sheaf_e), "common_mode_shift": float(common_shift),
                    "goertzel_spectral_ratio": float(sp),
                },
                compromised_nodes=comp,
            ))
        return reports
