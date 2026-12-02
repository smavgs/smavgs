from dataclasses import dataclass


@dataclass
class Bill:
    kwh: float
    total: float


class Energy:
    @staticmethod
    def calculate_bill(kwh: float) -> float:
        if kwh < 0:
            raise ValueError("kwh must be nonnegative")
        return round(kwh * 0.24, 2)

    @staticmethod
    def bill_for(kwh: float) -> Bill:
        return Bill(kwh=kwh, total=Energy.calculate_bill(kwh))


def echo_bytes(payload: bytes) -> bytes:
    return payload
