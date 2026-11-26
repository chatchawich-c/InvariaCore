from invariacore_dl._invariacore_dl import (
    DimInvariantNet,
    SheafGuard,
    SpectralObserverNet,
from importlib.metadata import PackageNotFoundError, version as _pkg_version
try:
    __version__ = _pkg_version("invariacore-dl")
except PackageNotFoundError:
    __version__ = "0.2.1"
)

__all__ = [
    "SheafGuard",
    "DimInvariantNet",
    "SpectralObserverNet",
    "__version__",
]
