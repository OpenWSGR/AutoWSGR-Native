//! 经审核的舰种表。English 是协议代号，Wiki 仅在参考缩写不同时填写。
//! 使用 compare_wiki 核对参考数据，修改前必须验证已发布的识别结果和别名。

use strum::{EnumIter, EnumProperty, IntoStaticStr};

/// 战舰少女R 中的舰船与设施类型。
///
/// 中文变体名和英文代号均为稳定接口。不要依赖枚举的整数值。
#[cfg_attr(feature = "pyo3", pyo3::pyclass(eq, from_py_object))]
#[derive(Debug, Clone, Copy, PartialEq, EnumIter, EnumProperty, IntoStaticStr)]
pub enum VesselType {
    #[strum(props(FullName = "航空母舰", English = "CV"))]
    航母,
    #[strum(props(FullName = "装甲航母", English = "AV"))]
    装母,
    #[strum(props(FullName = "轻型航母", English = "CVL"))]
    轻母,
    #[strum(props(FullName = "战列舰", English = "BB"))]
    战列,
    #[strum(props(FullName = "战列巡洋舰", English = "BC"))]
    战巡,
    #[strum(props(FullName = "航空战列舰", English = "BBV"))]
    航战,
    #[strum(props(FullName = "反舰导弹战列舰", English = "BBG"))]
    导战,
    #[strum(props(FullName = "防空导弹战列舰", English = "AABG", Wiki = "BG"))]
    防战,
    #[strum(props(FullName = "导弹大型巡洋舰", English = "BG", Wiki = "CBG"))]
    大巡,
    #[strum(props(FullName = "重巡洋舰", English = "CA"))]
    重巡,
    #[strum(props(FullName = "轻巡洋舰", English = "CL"))]
    轻巡,
    #[strum(props(FullName = "航空巡洋舰", English = "CAV"))]
    航巡,
    #[strum(props(FullName = "重雷装巡洋舰", English = "CLT"))]
    雷巡,
    #[strum(props(FullName = "反舰导弹巡洋舰", English = "KP"))]
    导巡,
    #[strum(props(FullName = "防空导弹巡洋舰", English = "CG"))]
    防巡,
    #[strum(props(FullName = "驱逐舰", English = "DD"))]
    驱逐,
    #[strum(props(FullName = "反舰导弹驱逐舰", English = "ASDG"))]
    导驱,
    #[strum(props(FullName = "防空导弹驱逐舰", English = "AADG"))]
    防驱,
    #[strum(props(FullName = "浅水重炮舰", English = "BM"))]
    重炮,
    #[strum(props(FullName = "潜水艇", English = "SS"))]
    潜艇,
    #[strum(props(FullName = "重炮潜艇", English = "SC"))]
    炮潜,
    #[strum(props(FullName = "导弹潜艇", English = "SSG"))]
    导潜,
    #[strum(props(FullName = "补给舰", English = "AP"))]
    补给,
    #[strum(props(FullName = "旗舰", English = "Elite"))]
    旗舰,
    #[strum(props(FullName = "岸防要塞", English = "Fortress"))]
    要塞,
    #[strum(props(FullName = "海军基地", English = "Port"))]
    港口,
    #[strum(props(FullName = "空军基地", English = "Airfield"))]
    机场,
    #[strum(props(FullName = "调谐舰", English = "NotDef", Wiki = "?"))]
    调谐,
    #[strum(props(FullName = "无", English = "NO"))]
    无,
}
