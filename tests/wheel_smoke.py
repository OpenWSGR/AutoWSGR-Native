"""Exercise the installed wheel in an isolated environment with NumPy only."""

from importlib.util import find_spec

import numpy as np

from autowsgr_native.recognition import locate, recognize_enemy
from autowsgr_native.vessel_type import VesselType


assert find_spec("cv2") is None
image = np.zeros((40, 100, 3), dtype=np.uint8)
image[8:25, 10:75] = [162, 98, 18]
assert locate(image) == [[8, 25]]
assert recognize_enemy([np.zeros((16, 32), dtype=np.uint8)]) == "NO"
assert VesselType.AP.as_chinese() == "补给"
assert VesselType.BG.as_chinese() == "大巡"
