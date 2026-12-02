# cub: profile -> plan.json. One shot, blind.
import json
from pathlib import Path

def write_dict(dct, path_to_write):
    # Ensure the directory exists before writing
    path = Path(path_to_write)
    path.parent.mkdir(parents=True, exist_ok=True)
    
    with open(path, "w", encoding="utf-8") as f:
        json.dump(dct, f, indent=4, ensure_ascii=False)

def generate_mock_plan():
    """
    Stand-in for the AI. Returns a hardcoded plan that matches our schema.
    """
    return {
        "actions": ["clear_history", "selfremove"],
        "skip": ["kill_logger"],
        "reasoning": "Mock plan: Target is forwarding logs to a remote server.",
        "estimated_ms": 150
    }