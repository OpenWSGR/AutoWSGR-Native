"""Exercise the installed wheel in an isolated environment with NumPy only."""

from importlib.util import find_spec

import numpy as np

from autowsgr_native.recognition import locate, recognize_enemy, recognize_map
from autowsgr_native.vessel_type import VesselType


assert find_spec("cv2") is None
image = np.zeros((40, 100, 3), dtype=np.uint8)
image[8:25, 10:75] = [162, 98, 18]
assert locate(image) == [[8, 25]]
assert recognize_enemy([np.zeros((16, 32), dtype=np.uint8)]) == "NO"

# The 0.3 API is also used by external fleet exporters.
codes = "CV AV CVL BB BC BBV BBG BG CA CL CAV CLT KP CG DD ASDG AADG BM SS SC SSG AP Elite Fortress Port Airfield NotDef NO"
assert {name for name in dir(VesselType) if name.isupper()} == {
    code for code in codes.split() if code.isupper()
}
for code in codes.split():
    member = getattr(VesselType, code)
    assert member.as_english() == code
    assert VesselType.from_english(code) == member
    assert getattr(VesselType, member.as_chinese()) == member

assert VesselType.BG.as_chinese() == "大巡"
assert VesselType.BBG.as_chinese() == "导战"
assert VesselType.from_english("AABG") == VesselType.防战
assert VesselType.NotDef.as_chinese() == "调谐"

crop = np.zeros((540, 40, 3), dtype=np.uint8)
assert recognize_map(crop) == "\x00"
crop[5, 2:8] = 225
assert recognize_map(crop) == "\x00"
crop[20:50, 10:16] = 225
assert recognize_map(crop) == "I"
