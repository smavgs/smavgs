"""Small read-only Graftcode receiver. The operator fixes the data directory."""
import json as _json
import os as _os
import subprocess as _subprocess


class SmavgsDemo:
    @staticmethod
    def brief(budget: int) -> str:
        """Return a bounded Smavgs context brief for the configured demo corpus."""
        if not 64 <= budget <= 2048:
            raise ValueError("choose a budget between 64 and 2048")
        output = _subprocess.check_output(
            [_os.environ.get("SMAVGS_BIN", "smavgs"), "brief", _os.environ["SMAVGS_DEMO_ROOT"],
             "--budget", str(budget)], timeout=15
        )
        return _json.loads(output)["text"]
