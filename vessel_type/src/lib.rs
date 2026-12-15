//! 舰种和设施使用稳定的协议代号。Wiki 缩写只用于核对参考数据。
mod catalog;

pub use catalog::VesselType;
use strum::EnumProperty;

impl VesselType {
    pub fn as_chinese(&self) -> &'static str {
        self.into()
    }

    pub fn as_english(&self) -> &'static str {
        self.get_str("English").unwrap()
    }

    /// 不参与识别结果序列化或协议解析。
    pub fn wiki_code(&self) -> &'static str {
        self.get_str("Wiki").unwrap_or_else(|| self.as_english())
    }

    pub fn as_full_name(&self) -> &'static str {
        self.get_str("FullName").unwrap()
    }

    pub fn from_chinese(s: &str) -> Option<Self> {
        use strum::IntoEnumIterator;
        Self::iter().find(|vt| vt.as_chinese() == s)
    }

    pub fn from_english(s: &str) -> Option<Self> {
        use strum::IntoEnumIterator;
        Self::iter().find(|vt| vt.as_english() == s)
    }
}

#[cfg(feature = "pyo3")]
#[pyo3::pymethods]
#[allow(non_upper_case_globals)] // 保留 Airfield、NotDef 等既有 Python 属性名。
impl VesselType {
    // 0.3 公开属性的固定集合。部分调用方依赖大写属性发现可选舰种，
    // 因此新收录的参考条目不会自动成为英文类属性。
    #[classattr]
    const CV: Self = Self::航母;
    #[classattr]
    const AV: Self = Self::装母;
    #[classattr]
    const CVL: Self = Self::轻母;
    #[classattr]
    const BB: Self = Self::战列;
    #[classattr]
    const BC: Self = Self::战巡;
    #[classattr]
    const BBV: Self = Self::航战;
    #[classattr]
    const BBG: Self = Self::导战;
    #[classattr]
    const BG: Self = Self::大巡;
    #[classattr]
    const CA: Self = Self::重巡;
    #[classattr]
    const CL: Self = Self::轻巡;
    #[classattr]
    const CAV: Self = Self::航巡;
    #[classattr]
    const CLT: Self = Self::雷巡;
    #[classattr]
    const KP: Self = Self::导巡;
    #[classattr]
    const CG: Self = Self::防巡;
    #[classattr]
    const DD: Self = Self::驱逐;
    #[classattr]
    const ASDG: Self = Self::导驱;
    #[classattr]
    const AADG: Self = Self::防驱;
    #[classattr]
    const BM: Self = Self::重炮;
    #[classattr]
    const SS: Self = Self::潜艇;
    #[classattr]
    const SC: Self = Self::炮潜;
    #[classattr]
    const SSG: Self = Self::导潜;
    #[classattr]
    const AP: Self = Self::补给;
    #[classattr]
    const Elite: Self = Self::旗舰;
    #[classattr]
    const Fortress: Self = Self::要塞;
    #[classattr]
    const Port: Self = Self::港口;
    #[classattr]
    const Airfield: Self = Self::机场;
    #[classattr]
    const NotDef: Self = Self::调谐;
    #[classattr]
    const NO: Self = Self::无;

    #[pyo3(name = "as_chinese")]
    fn py_as_chinese(&self) -> &'static str {
        self.as_chinese()
    }

    #[pyo3(name = "as_english")]
    fn py_as_english(&self) -> &'static str {
        self.as_english()
    }

    #[pyo3(name = "as_full_name")]
    fn py_as_full_name(&self) -> &'static str {
        self.as_full_name()
    }

    #[staticmethod]
    #[pyo3(name = "from_chinese")]
    fn py_from_chinese(s: String) -> Option<Self> {
        Self::from_chinese(&s)
    }

    #[staticmethod]
    #[pyo3(name = "from_english")]
    fn py_from_english(s: String) -> Option<Self> {
        Self::from_english(&s)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use strum::IntoEnumIterator;

    use super::*;

    #[test]
    fn test_iter() {
        for i in VesselType::iter() {
            assert!(i.as_english().is_ascii());
            assert_eq!(VesselType::from_chinese(i.as_chinese()), Some(i));
            assert_eq!(VesselType::from_english(i.as_english()), Some(i));
        }
    }

    #[test]
    fn protocol_codes_are_independent_of_wiki() {
        for (kind, code, wiki) in [
            (VesselType::大巡, "BG", "CBG"),
            (VesselType::导战, "BBG", "BBG"),
            (VesselType::防战, "AABG", "BG"),
            (VesselType::调谐, "NotDef", "?"),
        ] {
            assert_eq!(kind.as_english(), code);
            assert_eq!(kind.wiki_code(), wiki);
            assert_eq!(VesselType::from_english(code), Some(kind));
        }
    }

    #[test]
    fn test_names_unique() {
        let all: Vec<_> = VesselType::iter().collect();
        let uniq =
            |f: fn(&VesselType) -> &'static str| all.iter().map(&f).collect::<HashSet<_>>().len();
        assert_eq!(uniq(VesselType::as_chinese), all.len());
        assert_eq!(uniq(VesselType::as_english), all.len());
        assert_eq!(uniq(VesselType::as_full_name), all.len());
    }
}
