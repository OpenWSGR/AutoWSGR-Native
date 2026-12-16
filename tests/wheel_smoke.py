"""Exercise the installed wheel in an isolated environment with NumPy only."""

from importlib.util import find_spec

import numpy as np

from autowsgr_native.recognition import GlyphMatcher, locate, recognize_map


def layouts(pixels: np.ndarray):
    """Same logical pixels with different memory layouts, strides and offsets."""
    yield np.asfortranarray(pixels)
    yield pixels.swapaxes(0, 1).copy().swapaxes(0, 1)
    yield pixels[::-1].copy()[::-1]
    yield pixels[..., ::-1].copy()[..., ::-1]
    yield np.repeat(pixels, 2, axis=1)[:, 1::2]


assert find_spec("cv2") is None
assert find_spec("autowsgr_native.vessel_type") is None
image = np.zeros((40, 100, 3), dtype=np.uint8)
image[8:25, 10:75] = [162, 98, 18]
assert locate(image) == [[8, 25]]

# Simulate cropped, non-contiguous input. The matcher owns preprocessed templates.
rng = np.random.default_rng(312)
a, b = rng.integers(0, 255, (2, 16, 64), dtype=np.uint8)[:, :, ::2]
samples = [a.copy(), b.copy()]
matcher = GlyphMatcher(samples, regions=[["full", "left"], ["right", "full"]])
samples[0].fill(0)
assert matcher.match_indices([b, np.zeros_like(a), a]) == [1, None, 0]
assert matcher.match_indices([]) == []
assert GlyphMatcher([a, a]).match_indices([a]) == [0]
for bad_call in (
    lambda: GlyphMatcher([]),
    lambda: GlyphMatcher([np.zeros_like(a)]),
    lambda: GlyphMatcher([a], regions=[]),
    # Exercise runtime validation of a region outside the declared literal set.
    lambda: GlyphMatcher([a], regions=[["invalid"]]),  # ty: ignore[invalid-argument-type]
    lambda: GlyphMatcher([a.T]),
    lambda: matcher.match_indices([a.T]),
):
    try:
        bad_call()
    except ValueError:
        pass
    else:
        raise AssertionError("invalid glyph input was accepted")

crop = np.zeros((540, 40, 3), dtype=np.uint8)
assert recognize_map(crop) == "\x00"
crop[5, 2:8] = 225
assert recognize_map(crop) == "\x00"
crop[20:50, 10:16] = 225
assert recognize_map(crop) == "I"

# Both the template and the query may be views. A column-major byte dump would
# match the wrong template exactly, even though NumPy sees identical pixels.
glyph = a.copy()
scrambled = glyph.ravel(order="F").reshape(glyph.shape)
reference = GlyphMatcher([scrambled, glyph])
for view in layouts(glyph):
    assert np.array_equal(view, glyph)
    assert reference.match_indices([view]) == [1], view.strides
    assert GlyphMatcher([scrambled, view]).match_indices([glyph]) == [1], view.strides
for view in layouts(image):
    assert locate(view) == [[8, 25]], view.strides
for view in layouts(crop):
    assert recognize_map(view) == "I", view.strides
