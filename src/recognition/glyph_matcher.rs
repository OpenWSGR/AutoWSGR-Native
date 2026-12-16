//! 对一批定长灰度图块做模板匹配。调用者决定模板顺序、比较区域和序号的含义。

pub mod character_image;

use character_image::{CharacterImage, MatchMethod, MatchResult};

pub const WIDTH: usize = 32;
pub const HEIGHT: usize = 16;

/// 预处理后的模板可跨帧复用。只保存像素和可选的比较区域，不保留输入数组的引用。
pub struct Matcher {
    templates: Vec<CharacterImage>,
    regions: Option<Vec<Vec<MatchMethod>>>,
}

impl Matcher {
    /// `regions[i][j]` 决定候选 i 与当前最佳模板 j 竞争时使用哪个区域。
    pub fn new(
        templates: Vec<CharacterImage>,
        regions: Option<Vec<Vec<MatchMethod>>>,
    ) -> Result<Self, &'static str> {
        let n = templates.len();
        if n == 0 {
            return Err("at least one template is required");
        }
        if templates
            .iter()
            .any(|image| matches!(image, CharacterImage::Const))
        {
            return Err("templates must not be constant");
        }
        if let Some(rows) = &regions
            && (rows.len() != n || rows.iter().any(|row| row.len() != n))
        {
            return Err("regions must have shape (number of templates, number of templates)");
        }
        Ok(Self { templates, regions })
    }

    /// 结果与输入一一对应。纯色或所有候选均被拒绝时保留空位。
    pub fn match_indices(&self, images: &[CharacterImage]) -> Vec<Option<usize>> {
        images.iter().map(|image| self.best_index(image)).collect()
    }

    fn best_index(&self, image: &CharacterImage) -> Option<usize> {
        if matches!(image, CharacterImage::Const) {
            return None;
        }
        let mut best: Option<(usize, MatchResult)> = None;
        for (i, template) in self.templates.iter().enumerate() {
            let method = match (&self.regions, best) {
                (Some(rows), Some((j, _))) => rows[i][j],
                _ => MatchMethod::All,
            };
            let distance = image.calc_image_difference(template, method);
            if best.is_none_or(|(_, current)| distance < current) {
                best = Some((i, distance));
            }
        }
        match best {
            Some((i, MatchResult::Score(_))) => Some(i),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recognition::WrappedPixels;

    fn pattern(shift: usize, brightness: u8) -> CharacterImage {
        let pixels: Vec<_> = (0..WIDTH * HEIGHT)
            .map(|i| {
                if (i * (i + shift)) % 11 < 5 {
                    brightness
                } else {
                    0
                }
            })
            .collect();
        CharacterImage::from_wrapped_pixels(WrappedPixels {
            width: WIDTH,
            height: HEIGHT,
            channels: 1,
            pixels: &pixels,
        })
    }

    #[test]
    fn returns_ordered_indices_with_gaps_and_first_tie() {
        let a = pattern(3, 180);
        let b = pattern(7, 180);
        let matcher = Matcher::new(vec![a.clone(), b.clone(), a.clone()], None).unwrap();
        let inputs = [b, CharacterImage::Const, a, pattern(3, 20)];
        assert_eq!(
            matcher.match_indices(&inputs),
            [Some(1), None, Some(0), None]
        );
        assert!(matcher.match_indices(&[]).is_empty());
    }

    #[test]
    fn candidate_row_and_best_column_select_the_comparison_region() {
        use MatchMethod::{All, First, Last};
        // A is slightly different everywhere. B matches the left half exactly.
        let query = pattern(3, 180);
        let mut a = query.clone();
        let mut b = pattern(7, 180);
        if let (
            CharacterImage::Image { pixels: input, .. },
            CharacterImage::Image { pixels: first, .. },
            CharacterImage::Image { pixels: second, .. },
        ) = (&query, &mut a, &mut b)
        {
            for y in 0..HEIGHT {
                first[y].swap(2, 3);
                second[y][..WIDTH / 2].copy_from_slice(&input[y][..WIDTH / 2]);
            }
        }
        let run = |method| {
            let regions = vec![vec![All, Last], vec![method, All]];
            let matcher = Matcher::new(vec![a.clone(), b.clone()], Some(regions)).unwrap();
            matcher.match_indices(std::slice::from_ref(&query))
        };
        assert_eq!(run(All), [Some(0)]);
        assert_eq!(run(First), [Some(1)]);
        assert_eq!(run(Last), [Some(0)]);
    }

    #[test]
    fn rejects_invalid_templates_and_regions() {
        let a = pattern(3, 180);
        assert!(Matcher::new(vec![], None).is_err());
        assert!(Matcher::new(vec![CharacterImage::Const], None).is_err());
        assert!(Matcher::new(vec![a.clone()], Some(vec![])).is_err());
        assert!(Matcher::new(vec![a], Some(vec![vec![]])).is_err());
    }
}
