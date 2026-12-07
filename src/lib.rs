#![forbid(unsafe_code)]
//! Craft PDF document, page-range, and annotation engine for SigmaOS.

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum PdfError {
    #[error("page number {0} out of range (1..={1})")]
    PageOutOfRange(usize, usize),
    #[error("invalid page range {start}..={end}")]
    InvalidRange { start: usize, end: usize },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Annotation {
    pub page: usize,
    pub author: String,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PdfPage {
    pub width_pt: u32,
    pub height_pt: u32,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PdfDocument {
    pub title: String,
    pub pages: Vec<PdfPage>,
    pub annotations: Vec<Annotation>,
}

impl PdfDocument {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            pages: Vec::new(),
            annotations: Vec::new(),
        }
    }

    pub fn add_page(&mut self, text: impl Into<String>) {
        self.pages.push(PdfPage {
            width_pt: 595,
            height_pt: 842,
            text: text.into(),
        });
    }

    pub fn annotate(
        &mut self,
        page: usize,
        author: impl Into<String>,
        note: impl Into<String>,
    ) -> Result<(), PdfError> {
        if page == 0 || page > self.pages.len() {
            return Err(PdfError::PageOutOfRange(page, self.pages.len()));
        }
        self.annotations.push(Annotation {
            page,
            author: author.into(),
            note: note.into(),
        });
        Ok(())
    }

    pub fn merge(&mut self, other: &PdfDocument) {
        let offset = self.pages.len();
        self.pages.extend(other.pages.iter().cloned());
        for ann in &other.annotations {
            self.annotations.push(Annotation {
                page: ann.page + offset,
                author: ann.author.clone(),
                note: ann.note.clone(),
            });
        }
    }

    pub fn extract_range(&self, start: usize, end: usize) -> Result<PdfDocument, PdfError> {
        if start == 0 || start > end || end > self.pages.len() {
            return Err(PdfError::InvalidRange { start, end });
        }
        let mut out = PdfDocument::new(format!("{} (pp.{start}-{end})", self.title));
        out.pages = self.pages[start - 1..end].to_vec();
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pdf_merge_extract_and_annotate_aaa() {
        // Arrange
        let mut a = PdfDocument::new("Part A");
        a.add_page("Page 1");
        let mut b = PdfDocument::new("Part B");
        b.add_page("Page 2");
        b.annotate(1, "Reviewer", "Looks good").unwrap();

        // Act
        a.merge(&b);
        let sub = a.extract_range(2, 2).unwrap();

        // Assert
        assert_eq!(a.pages.len(), 2);
        assert_eq!(a.annotations[0].page, 2);
        assert_eq!(sub.pages[0].text, "Page 2");
    }

    #[test]
    fn test_invalid_page_range_fails_fast_aaa() {
        // Arrange
        let mut doc = PdfDocument::new("Empty");
        doc.add_page("Only");

        // Act & Assert
        assert_eq!(
            doc.annotate(5, "A", "B"),
            Err(PdfError::PageOutOfRange(5, 1))
        );
        assert!(matches!(
            doc.extract_range(2, 1),
            Err(PdfError::InvalidRange { .. })
        ));
    }
}
