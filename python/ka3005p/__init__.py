# The import name of 0.7.x and of the upstream project, kept so that scripts
# written with "from ka3005p import PowerSupply" run unchanged. New code
# imports psuctl.
import warnings

from psuctl import PowerSupply

warnings.warn(
    "the module ka3005p is now called psuctl: use 'from psuctl import PowerSupply'",
    DeprecationWarning,
    stacklevel=2,
)

__all__ = ["PowerSupply"]
