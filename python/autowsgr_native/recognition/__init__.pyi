""":mod:`autowsgr_native.recognition` 的类型存根。"""

from typing import Literal

import numpy as np
from numpy.typing import NDArray

__all__ = ["GlyphMatcher", "locate", "recognize_map"]

def locate(img: NDArray[np.uint8]) -> list[list[int]]:
    """定位截图中舰名文字所在的行带。

    Parameters
    ----------
    img:
        形状为 ``(H, W, 3)`` 的 BGR ``uint8`` 数组（例如 ``cv2.imread`` 的输出）。

    Returns
    -------
    list[list[int]]
        由 ``[top, bottom]`` 行索引对组成的列表，每对为名称所在图像的上下界。
    """

class GlyphMatcher:
    """一次预处理一组 16×32 灰度模板，多次匹配。所有数组均为 uint8。

    regions[i][j] 表示候选 i 与当前最佳模板 j 比较时使用的区域。
    默认比较整图。模板顺序由调用者决定，距离相同时保留靠前的模板。
    """

    def __init__(
        self,
        templates: list[NDArray[np.uint8]],
        *,
        regions: list[list[Literal["full", "left", "right"]]] | None = None,
    ) -> None: ...
    def match_indices(self, images: list[NDArray[np.uint8]]) -> list[int | None]:
        """按输入顺序返回从 0 开始的模板序号。纯色或无有效匹配时返回 None。"""

def recognize_map(img: NDArray[np.uint8]) -> str:
    """根据图标识别地图节点。

    Parameters
    ----------
    img:
        形状为 ``(H, W, 3)`` 的 BGR ``uint8`` 数组。

    Returns
    -------
    str
        分类节点的单字符字符串（``A``-``J``）；识别失败时返回 NUL 字符（``'\\x00'``）。
    """
