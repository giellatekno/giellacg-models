//! The analysis of a reading: everything after the lemma.

use crate::pos::Pos;
use crate::tag::Tag;

/// The analysis of a reading, that is, its tags after the lemma, interpreted.
///
/// ```not_rust
///                                       _- rightmost tag recognized as a pos
///                                       |
///            ---- secondary_tags ----  pos --- tags ---- weight  func  deprel
///            ----------------- all_tags() -----------
///  "atnit"   Ex/V Ex/TV Der/PassL <mv>  V  IV Ind Prs Sg3 <W:0.0> @FMV #8->0
/// ```
///
/// Note that the pos is *also* the first element of `tags`, as `Tag::Pos`.
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Analysis<'a> {
    /// Tags in front of the (rightmost) pos. For a derived word, these are
    /// the tags of what it was derived from, e.g. `Ex/V`, `Der/PassL`, and
    /// also special tags like `<mv>`, `<aux>`, `<ehead>`.
    pub secondary_tags: Vec<Tag<'a>>,

    /// Part-Of-Speech. Called ordklasse ("word class") in Norwegian.
    pub pos: Pos,

    /// The pos (as [`Tag::Pos`]), and the tags after it.
    pub tags: Vec<Tag<'a>>,

    /// The weight, from `<W:…>`.
    pub weight: Option<f64>,

    /// Syntactic function, without the `@`. e.g. `>N` or `HNOUN`.
    pub func: Option<&'a str>,

    /// Dependency relation from a `#X->Y` tag, as `(X, Y)`. Only the
    /// giella-cg text format has this as a tag; in vislcg3's JSON it is on
    /// the cohort, see [`Cohort::dep`](crate::Cohort::dep).
    pub deprel: Option<(usize, usize)>,
}

impl<'a> Analysis<'a> {
    /// Interpret a reading's tags, in order, as they come after the lemma.
    /// The tags include the weight (`<W:0.0>`), function (`@SUBJ>`) and, in
    /// the text format, the dependency (`#3->1`).
    ///
    /// Returns `None` if the reading has no analysis, which the FST marks
    /// with a `?` as the first tag (e.g. `"?"`, or `"?", "@X"` after CG).
    ///
    /// ```
    /// use giellacg_models::{Analysis, Pos, Tag};
    /// let a = Analysis::from_tags(["N", "Sem/Hum", "Sg", "Nom", "<W:0.0>", "@SUBJ>"]).unwrap();
    /// assert_eq!(a.pos, Pos::N);
    /// assert_eq!(a.tags, [Tag::Pos(Pos::N), Tag::Sem("Hum"), Tag::Sg, Tag::Nom]);
    /// assert_eq!(a.func, Some("SUBJ>"));
    /// assert_eq!(a.weight, Some(0.0));
    /// ```
    pub fn from_tags<I>(tags: I) -> Option<Analysis<'a>>
    where
        I: IntoIterator<Item = &'a str>,
        I::IntoIter: Clone,
    {
        let tags = tags.into_iter();
        if tags.clone().next() == Some("?") {
            return None;
        }

        // The pos is the rightmost tag that parses as a pos. The tags before
        // it are secondary tags, the ones after are the tags proper.
        let pos_i = tags
            .clone()
            .enumerate()
            .filter_map(|(i, t)| Some((i, t.parse::<Pos>().ok()?)))
            .last();

        let mut analysis = Analysis::default();
        // without a pos, everything counts as tags (after the pos)
        let mut before_pos = pos_i.is_some();

        for (i, el) in tags.enumerate() {
            if let Some((pos_i, pos)) = pos_i
                && i == pos_i
            {
                analysis.pos = pos;
                analysis.tags.push(Tag::Pos(pos));
                before_pos = false;
            } else if let Some(w) = el.strip_prefix("<W:").and_then(|w| w.strip_suffix('>'))
                && let Ok(w) = w.parse::<f64>()
            {
                analysis.weight = Some(w);
            } else if let Some(func) = el.strip_prefix('@') {
                analysis.func = Some(func);
            } else if let Some(deprel) = el.strip_prefix('#').and_then(parse_deprel) {
                analysis.deprel = Some(deprel);
            } else if before_pos {
                analysis.secondary_tags.push(Tag::parse(el));
            } else {
                analysis.tags.push(Tag::parse(el));
            }
        }

        Some(analysis)
    }

    /// Is this a derived word (does it have a `Der/…` tag)?
    pub fn is_derived(&self) -> bool {
        self.all_tags().any(|tag| tag.is_der())
    }

    /// All tags: the secondary tags, the pos, and the tags after it.
    /// Not the weight, function or dependency.
    pub fn all_tags(&self) -> impl Iterator<Item = &Tag<'a>> {
        self.secondary_tags.iter().chain(self.tags.iter())
    }

    /// The analysis as giella-cg text, i.e. the part after the lemma on a
    /// reading line: `N Sem/Hum Sg Nom <W:0.0> @SUBJ> #2->3`.
    pub fn to_giellacg_string(&self) -> String {
        use std::fmt::Write;
        let mut out = String::new();
        for tag in self.all_tags() {
            if !out.is_empty() {
                out.push(' ');
            }
            write!(out, "{tag}").expect("can write to String");
        }
        if let Some(weight) = self.weight {
            write!(out, " <W:{weight:?}>").expect("can write to String");
        }
        if let Some(func) = self.func {
            write!(out, " @{func}").expect("can write to String");
        }
        if let Some((a, b)) = self.deprel {
            write!(out, " #{a}->{b}").expect("can write to String");
        }
        out
    }
}

/// Parse the `X->Y` of a `#X->Y` dependency tag.
fn parse_deprel(s: &str) -> Option<(usize, usize)> {
    let (a, b) = s.split_once("->")?;
    Some((a.parse().ok()?, b.parse().ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn question_mark_is_no_analysis() {
        assert_eq!(Analysis::from_tags(["?"]), None);
        assert_eq!(Analysis::from_tags(["?", "@X"]), None);
    }

    #[test]
    fn secondary_tags_before_rightmost_pos() {
        let a = Analysis::from_tags(
            "Ex/V Ex/TV Der/PassL <mv> V IV Ind Prs Sg3 <W:0.0> @FMV #8->0".split(' '),
        )
        .unwrap();
        assert_eq!(a.pos, Pos::V);
        assert_eq!(
            a.secondary_tags,
            [
                Tag::Ex(Pos::V),
                Tag::Unknown("TV"),
                Tag::Der("PassL"),
                Tag::Unknown("<mv>")
            ]
        );
        assert_eq!(
            a.tags,
            [Tag::Pos(Pos::V), Tag::IV, Tag::Ind, Tag::Prs, Tag::Sg3]
        );
        assert_eq!(a.func, Some("FMV"));
        assert_eq!(a.deprel, Some((8, 0)));
        assert_eq!(a.weight, Some(0.0));
        assert!(a.is_derived());
    }

    #[test]
    fn no_pos() {
        let a = Analysis::from_tags(["PUNCT", "MIDDLE", "<W:0.0>", "@CVP"]).unwrap();
        assert_eq!(a.pos, Pos::Unknown);
        assert!(a.secondary_tags.is_empty());
        assert_eq!(a.tags, [Tag::Unknown("PUNCT"), Tag::Unknown("MIDDLE")]);
        assert_eq!(a.func, Some("CVP"));
    }

    #[test]
    fn to_giellacg_string() {
        let s = "Ex/V Der/PassL <mv> V IV Ind Prs Sg3 <W:0.0> @FMV #8->0";
        let a = Analysis::from_tags(s.split(' ')).unwrap();
        assert_eq!(a.to_giellacg_string(), s);
    }
}
