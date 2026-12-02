"""Typed facade over Python math for reproducible agent-discovery measurements."""
import math


def acos(value: float) -> float:
    """Return the arc cosine (measured in radians) of x."""
    return math.acos(value)


def acosh(value: float) -> float:
    """Return the inverse hyperbolic cosine of x."""
    return math.acosh(value)


def asin(value: float) -> float:
    """Return the arc sine (measured in radians) of x."""
    return math.asin(value)


def asinh(value: float) -> float:
    """Return the inverse hyperbolic sine of x."""
    return math.asinh(value)


def atan(value: float) -> float:
    """Return the arc tangent (measured in radians) of x."""
    return math.atan(value)


def atanh(value: float) -> float:
    """Return the inverse hyperbolic tangent of x."""
    return math.atanh(value)


def ceil(value: float) -> int:
    """Return the ceiling of x as an Integral."""
    return math.ceil(value)


def cos(value: float) -> float:
    """Return the cosine of x (measured in radians)."""
    return math.cos(value)


def cosh(value: float) -> float:
    """Return the hyperbolic cosine of x."""
    return math.cosh(value)


def degrees(value: float) -> float:
    """Convert angle x from radians to degrees."""
    return math.degrees(value)


def erf(value: float) -> float:
    """Error function at x."""
    return math.erf(value)


def erfc(value: float) -> float:
    """Complementary error function at x."""
    return math.erfc(value)


def exp(value: float) -> float:
    """Return e raised to the power of x."""
    return math.exp(value)


def expm1(value: float) -> float:
    """Return exp(x)-1."""
    return math.expm1(value)


def fabs(value: float) -> float:
    """Return the absolute value of the float x."""
    return math.fabs(value)


def floor(value: float) -> int:
    """Return the floor of x as an Integral."""
    return math.floor(value)


def gamma(value: float) -> float:
    """Gamma function at x."""
    return math.gamma(value)


def isfinite(value: float) -> bool:
    """Return True if x is neither an infinity nor a NaN, and False otherwise."""
    return math.isfinite(value)


def isinf(value: float) -> bool:
    """Return True if x is a positive or negative infinity, and False otherwise."""
    return math.isinf(value)


def isnan(value: float) -> bool:
    """Return True if x is a NaN (not a number), and False otherwise."""
    return math.isnan(value)


def lgamma(value: float) -> float:
    """Natural logarithm of absolute value of Gamma function at x."""
    return math.lgamma(value)


def log10(value: float) -> float:
    """Return the base 10 logarithm of x."""
    return math.log10(value)


def log1p(value: float) -> float:
    """Return the natural logarithm of 1+x (base e)."""
    return math.log1p(value)


def log2(value: float) -> float:
    """Return the base 2 logarithm of x."""
    return math.log2(value)


def radians(value: float) -> float:
    """Convert angle x from degrees to radians."""
    return math.radians(value)


def sin(value: float) -> float:
    """Return the sine of x (measured in radians)."""
    return math.sin(value)


def sinh(value: float) -> float:
    """Return the hyperbolic sine of x."""
    return math.sinh(value)


def sqrt(value: float) -> float:
    """Return the square root of x."""
    return math.sqrt(value)


def tan(value: float) -> float:
    """Return the tangent of x (measured in radians)."""
    return math.tan(value)


def tanh(value: float) -> float:
    """Return the hyperbolic tangent of x."""
    return math.tanh(value)


def trunc(value: float) -> int:
    """Truncates the Real x to the nearest Integral toward 0."""
    return math.trunc(value)
