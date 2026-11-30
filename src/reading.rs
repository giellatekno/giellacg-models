//! A reading: a lemma with its analysis, and maybe a sub-reading.

use crate::analysis::Analysis;

/// A reading, that is, one possible analysis of a word form.
///
/// In the giella-cg text format a reading is one line, and its sub-reading
/// is the next line, indented one more level. In vislcg3's JSON it is the
/// `"s"` field. Sub-readings are used for compounds and derivations: the
/// top reading is the *last* part of the word, its sub-reading the part
/// before that, and so on.
///
/// ```not_rust
/// "<vurkkodanvásttuid>"
///     "vástu" N Sem/Dummytag Pl Acc <W:0.0> @-F<OBJ #22->19        <- reading
///         "vurkkodit" Ex/V TV Der/NomAct N Cmp/SgNom Cmp <W:0.0>   <- its sub
/// ```
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Reading<'a> {
    /// The lemma (base form) of the reading.
    pub lemma: &'a str,
    /// The analysis, or `None` if the word form has no analysis (`?`).
    pub analysis: Option<Analysis<'a>>,
    /// The sub-reading, if any.
    pub sub: Option<Box<Reading<'a>>>,
}

impl<'a> Reading<'a> {
    /// A reading with no sub-reading, from its lemma and its tags.
    /// See [`Analysis::from_tags`].
    pub fn from_tags<I>(lemma: &'a str, tags: I) -> Reading<'a>
    where
        I: IntoIterator<Item = &'a str>,
        I::IntoIter: Clone,
    {
        Reading {
            lemma,
            analysis: Analysis::from_tags(tags),
            sub: None,
        }
    }

    /// This reading, followed by its sub-reading, that one's sub-reading,
    /// and so on.
    pub fn chain(&self) -> impl Iterator<Item = &Reading<'a>> {
        std::iter::successors(Some(self), |r| r.sub.as_deref())
    }

    /// Does this reading have a sub-reading (is it a compound or derivation
    /// that the analyser put together)?
    pub fn has_sub(&self) -> bool {
        self.sub.is_some()
    }

    /// The reading as giella-cg text lines, each indented with `indent`
    /// tabs (sub-readings with one more), and ending with a newline.
    pub fn to_giellacg_string(&self, indent: usize) -> String {
        let mut out = String::new();
        for (i, reading) in self.chain().enumerate() {
            for _ in 0..indent + i {
                out.push('\t');
            }
            out.push('"');
            out.push_str(reading.lemma);
            out.push_str("\" ");
            match reading.analysis {
                Some(ref analysis) => out.push_str(&analysis.to_giellacg_string()),
                None => out.push('?'),
            }
            out.push('\n');
        }
        out
    }
}
