//! A cohort: a word form and its readings.

use crate::reading::Reading;

/// A cohort, that is, a word form, and all its readings. After
/// disambiguation there is usually one reading left, but there can be
/// several, or none.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Cohort<'a> {
    /// The word form, as it was in the text.
    pub word_form: &'a str,
    /// The readings of the word form. There may be none.
    pub readings: Vec<Reading<'a>>,
    /// The dependency relation, as `(self, head)`. `self` starts at 1 in
    /// each sentence, a `head` of 0 is the root, and `head == self` means
    /// "no head". `None` if the analysis had no dependency information.
    pub dep: Option<(usize, usize)>,
}

impl<'a> Cohort<'a> {
    /// The first reading that has an analysis.
    pub fn first_reading_with_analysis(&self) -> Option<&Reading<'a>> {
        self.readings.iter().find(|r| r.analysis.is_some())
    }
}
