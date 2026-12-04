"""📮 Read the completed browser phase while its source owner retains the snapshot."""
import re


def grouped_phase_receipt(path, owner_path=None):
    """🔏 Accept only a complete terminal browser phase receipt."""
    try:
        receipt = path.read_text(encoding="utf-8")
    except FileNotFoundError:
        receipt = ""
    if not receipt.endswith("\n"):
        if owner_path is not None and owner_path.is_file():
            owner = owner_path.read_text(encoding="utf-8")
            if re.fullmatch(r"[a-z][a-z0-9-]* status=[0-9]+\n", owner):
                raise ValueError(f"{owner_path.name} ended without {path.name}")
        return None
    if not re.fullmatch(r"[a-z][a-z0-9-]* status=[0-9]+\n", receipt):
        raise ValueError(f"Invalid grouped browser phase at {path}")
    if receipt.startswith("source-custody "):
        raise ValueError(f"Grouped browser source custody failed at {path}")
    return receipt.rstrip("\n")
