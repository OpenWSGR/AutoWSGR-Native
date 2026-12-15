use numpy::{PyArrayMethods, PyReadonlyArray2, PyReadonlyArray3, PyUntypedArrayMethods};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use std::borrow::Cow;

/// Private native (Rust) backend module for the `autowsgr_native` package.
///
/// This is the single shared extension that backs every feature subpackage.
/// Prefer the public feature packages (e.g. `autowsgr_native.recognition`),
/// which re-export the functions defined here with documentation and types.
#[pyo3::pymodule]
mod _native {
    use super::*;
    use ::autowsgr_native::recognition::{
        WrappedPixels,
        glyph_matcher::{
            self, Matcher,
            character_image::{CharacterImage, MatchMethod},
        },
        image::BGRImage,
    };

    #[pyfunction]
    fn locate(img: PyReadonlyArray3<u8>) -> PyResult<Vec<[i32; 2]>> {
        let shape = img.shape();
        if shape[2] != 3 {
            return Err(PyValueError::new_err(format!(
                "expected 3-channel BGR image, got {} channels",
                shape[2]
            )));
        }
        let (height, width) = (shape[0], shape[1]);
        let pixels = if let Ok(slice) = img.as_slice() {
            Cow::Borrowed(slice)
        } else {
            Cow::Owned(img.to_owned_array().into_raw_vec_and_offset().0)
        };
        let wrapped = WrappedPixels {
            width,
            height,
            channels: 3,
            pixels: &pixels,
        };
        let bgr = BGRImage::from_wrapped_pixels(wrapped);
        Ok(::autowsgr_native::recognition::locator::locate(&bgr))
    }

    #[pyclass(frozen, module = "autowsgr_native.recognition")]
    struct GlyphMatcher(Matcher);

    #[pymethods]
    impl GlyphMatcher {
        #[new]
        #[pyo3(signature = (templates, *, regions=None))]
        fn new(
            templates: Vec<PyReadonlyArray2<u8>>,
            regions: Option<Vec<Vec<String>>>,
        ) -> PyResult<Self> {
            let templates = glyphs(&templates)?;
            let regions = regions.map(parse_regions).transpose()?;
            Matcher::new(templates, regions)
                .map(Self)
                .map_err(PyValueError::new_err)
        }

        fn match_indices(&self, images: Vec<PyReadonlyArray2<u8>>) -> PyResult<Vec<Option<usize>>> {
            Ok(self.0.match_indices(&glyphs(&images)?))
        }
    }

    fn parse_regions(rows: Vec<Vec<String>>) -> PyResult<Vec<Vec<MatchMethod>>> {
        fn parse(name: String) -> PyResult<MatchMethod> {
            match name.as_str() {
                "full" => Ok(MatchMethod::All),
                "left" => Ok(MatchMethod::First),
                "right" => Ok(MatchMethod::Last),
                _ => Err(PyValueError::new_err(format!("invalid region: {name}"))),
            }
        }

        rows.into_iter()
            .map(|row| row.into_iter().map(parse).collect())
            .collect()
    }

    fn glyphs(images: &[PyReadonlyArray2<u8>]) -> PyResult<Vec<CharacterImage>> {
        let mut char_images: Vec<CharacterImage> = Vec::with_capacity(images.len());
        for img in images {
            let shape = img.shape();
            let (height, width) = (shape[0], shape[1]);
            if height != glyph_matcher::HEIGHT || width != glyph_matcher::WIDTH {
                return Err(PyValueError::new_err(format!(
                    "expected grayscale image with shape (16, 32), got shape {:?}",
                    shape
                )));
            }
            let pixels = if let Ok(slice) = img.as_slice() {
                Cow::Borrowed(slice)
            } else {
                Cow::Owned(img.to_owned_array().into_raw_vec_and_offset().0)
            };
            let wrapped = WrappedPixels {
                width,
                height,
                channels: 1,
                pixels: &pixels,
            };
            char_images.push(CharacterImage::from_wrapped_pixels(wrapped));
        }
        Ok(char_images)
    }

    #[pyfunction]
    fn recognize_map(img: PyReadonlyArray3<u8>) -> PyResult<String> {
        let shape = img.shape();
        if shape[2] != 3 {
            return Err(PyValueError::new_err(format!(
                "expected 3-channel BGR image, got {} channels",
                shape[2]
            )));
        }
        let (height, width) = (shape[0], shape[1]);
        let pixels = if let Ok(slice) = img.as_slice() {
            Cow::Borrowed(slice)
        } else {
            Cow::Owned(img.to_owned_array().into_raw_vec_and_offset().0)
        };
        let wrapped = WrappedPixels {
            width,
            height,
            channels: 3,
            pixels: &pixels,
        };
        let bgr = BGRImage::from_wrapped_pixels(wrapped);
        let result = ::autowsgr_native::recognition::recognize_map::recognize_map(&bgr);
        Ok(result.to_string())
    }
}
