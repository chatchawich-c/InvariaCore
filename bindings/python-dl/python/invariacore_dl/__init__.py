from importlib.metadata import PackageNotFoundError, version as _pkg_version

try:
    __version__ = _pkg_version("invariacore-dl")
except PackageNotFoundError:
    __version__ = "0.2.2"

from invariacore_dl._invariacore_dl import (
    DimInvariantNet,
    SheafGuard,
    SpectralObserverNet,
    emit_lean4,
    emit_smt2,
)

__all__ = [
    "SheafGuard",
    "DimInvariantNet",
    "SpectralObserverNet",
    "emit_smt2",
    "emit_lean4",
    "__version__",
]
