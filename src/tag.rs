//! Morphological tags
//!
//! see https://giellalt.github.io/lang/common/MorphologicalTags.html

use crate::pos::{Pos, PosFromStrError};

impl From<Pos> for Tag<'_> {
    fn from(value: Pos) -> Self {
        Self::Pos(value)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub enum Tag<'a> {
    /// A plan POS by itself.
    Pos(Pos),
    Pl,
    Sg,
    Indef,
    /// Essive
    Ess,

    /// Arab numerals (a "number" can also be a word, e.g. "one", but "1" is
    /// an arabic numeral
    Arab,

    /// Attribute
    Attr,

    /// Ordinal
    Ord,

    /// Illative
    Ill,

    /// Locative
    Loc,

    /// Indicative
    Ind,

    /// Infintive
    Inf,

    /// Perfect participle
    PrfPrc,

    /// Present participle
    PrsPrc,

    /// Neutral (gender?)
    Neu,

    /// Gerundium
    Ger,

    /// Actio
    Actio,

    /// Cmp/xxx
    Cmp(&'a str),

    /// Potential
    Pot,

    /// Conditional (mood)
    Cond,

    /// Imperative (mood)
    Imprt,

    /// Verbal genitive
    VGen,

    /// Verbal abessive
    VAbess,

    /// Supine
    Sup,

    /// Present tense
    Prs,

    /// Nomen Actiones
    NomAg,

    /// Past tense (preteritum)
    Prt,

    /// First person singular
    Sg1,

    /// Second person singular
    Sg2,

    /// Third person singular
    Sg3,

    /// Southern Form (dialectal. sme only?)
    South,

    /// Dual
    Du,

    /// First person dual
    Du1,

    /// Second person dual
    Du2,

    /// Third person dual
    Du3,

    /// Derivation
    Der(&'a str),

    /// First person plural
    Pl1,

    /// Second person plural
    Pl2,

    /// Third person plural
    Pl3,

    /// Abbreviation
    ABBR,

    /// Negative form of the verb
    ConNeg,

    /// Negative form of the verb (II)
    ConNegII,

    /// Transitive verb
    TV,

    /// Intransitive verb
    IV,

    /// Question particle
    Qst,

    /// ??? used in sma
    Ela,

    /// Ine used in sma
    Ine,

    /// Foc ... focal?
    Foc(&'a str),

    /// Demonstrative
    Dem,

    /// Acronym
    Acr,

    /// Accusative
    Acc,

    /// Comitative
    Com,

    /// Nominative
    Nom,

    /// Genitive
    Gen,

    /// Gram
    Gram(&'a str),

    /// For a derived word, indicates which POS the word "used to be",
    /// E.g. "Ex/V" - "this word is derived from a verb".
    Ex(Pos),

    /// Error, specific error inside. E.g. `Err/Orth`
    Err(&'a str),

    /// Semantic tag, e.g. "Sem/Anim". The general form is "Sem/*". Many
    /// things are possible
    Sem(&'a str),

    /// Allegro
    Allegro,

    /// Some other, unknown tag.
    Unknown(&'a str),

    /// First person dual possessive suffix
    PxDu1,
    /// Second person dual possessive suffix
    PxDu2,
    /// Third person dual possessive suffix
    PxDu3,
    /// First person plural possessive suffix
    PxPl1,
    /// Second person plural possessive suffix
    PxPl2,
    /// Third person plural possessive suffix
    PxPl3,
    /// First person singular possessive suffix
    PxSg1,
    /// Second person singular possessive suffix
    PxSg2,
    /// Third person singular possessive suffix
    PxSg3,
}

impl std::fmt::Display for Tag<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use Tag::*;
        match self {
            Tag::Pos(pos) => write!(f, "{pos}"),
            ABBR => write!(f, "ABBR"),
            Acc => write!(f, "Acc"),
            Acr => write!(f, "Acr"),
            Actio => write!(f, "Actio"),
            Allegro => write!(f, "Allegro"),
            Attr => write!(f, "Attr"),
            Arab => write!(f, "Arab"),
            Cmp(s) => write!(f, "Cmp/{s}"),
            Com => write!(f, "Com"),
            Ord => write!(f, "Ord"),
            ConNeg => write!(f, "ConNeg"),
            ConNegII => write!(f, "ConNegII"),
            Cond => write!(f, "Cond"),
            Du => write!(f, "Du"),
            Du1 => write!(f, "Du1"),
            Du2 => write!(f, "Du2"),
            Du3 => write!(f, "Du3"),
            Dem => write!(f, "Dem"),
            Der(s) => write!(f, "Der/{s}"),
            Ind => write!(f, "Ind"),
            Ela => write!(f, "Ela"),
            Err(s) => write!(f, "Err/{s}"),
            Ess => write!(f, "Ess"),
            Gram(s) => write!(f, "Gram/{s}"),
            Ex(pos) => write!(f, "Ex/{pos}"),
            Foc(s) => write!(f, "Foc/{s}"),
            Gen => write!(f, "Gen"),
            Ger => write!(f, "Ger"),
            Neu => write!(f, "Neu"),
            NomAg => write!(f, "NomAg"),
            Ill => write!(f, "Ill"),
            Imprt => write!(f, "Imprt"),
            Indef => write!(f, "Indef"),
            Ine => write!(f, "Ine"),
            Inf => write!(f, "Inf"),
            IV => write!(f, "IV"),
            Loc => write!(f, "Loc"),
            Nom => write!(f, "Nom"),
            Pl => write!(f, "Pl"),
            Pl1 => write!(f, "Pl1"),
            Pl2 => write!(f, "Pl2"),
            Pl3 => write!(f, "Pl3"),
            Pot => write!(f, "Pot"),
            PrfPrc => write!(f, "PrfPrc"),
            Prs => write!(f, "Prs"),
            PrsPrc => write!(f, "PrsPrc"),
            Prt => write!(f, "Prt"),
            PxDu1 => write!(f, "PxDu1"),
            PxDu2 => write!(f, "PxDu2"),
            PxDu3 => write!(f, "PxDu3"),
            PxPl1 => write!(f, "PxPl1"),
            PxPl2 => write!(f, "PxPl2"),
            PxPl3 => write!(f, "PxPl3"),
            PxSg1 => write!(f, "PxSg1"),
            PxSg2 => write!(f, "PxSg2"),
            PxSg3 => write!(f, "PxSg3"),
            Qst => write!(f, "Qst"),
            Sem(s) => write!(f, "Sem/{s}"),
            South => write!(f, "South"),
            Sg => write!(f, "Sg"),
            Sg1 => write!(f, "Sg1"),
            Sg2 => write!(f, "Sg2"),
            Sg3 => write!(f, "Sg3"),
            Sup => write!(f, "Sup"),
            TV => write!(f, "TV"),
            Unknown(s) => write!(f, "{s}"),
            VAbess => write!(f, "VAbess"),
            VGen => write!(f, "VGen"),
            //_ => write!(f, "nothin'"),
        }
    }
}

impl<'a> Tag<'a> {
    pub fn is_pos(&self) -> bool {
        matches!(self, Tag::Pos(_))
    }

    pub fn is_sem(&self) -> bool {
        matches!(self, Tag::Sem(_))
    }

    /// If it's any of the "angle bracketed" tags, shown as "<TAG>"
    pub fn is_angle_bracketed(&self) -> bool {
        matches!(self, Tag::Unknown(s) if s.starts_with("<"))
    }

    pub fn is_err_starts_with(&self, s: &str) -> bool {
        matches!(self, Tag::Err(x) if x.starts_with(s))
    }

    pub fn is_der(&self) -> bool {
        matches!(self, Tag::Der(_))
    }
}

impl<'a> Tag<'a> {
    /// Interpret a single tag string, such as `"N"`, `"Sem/Hum"` or
    /// `"<mv>"`. Never fails: anything not recognized is [`Tag::Unknown`].
    ///
    /// Note: the special tags `<W:…>` (weight), `@…` (function) and `#a->b`
    /// (dependency) are not handled here, see
    /// [`Analysis::from_tags`](crate::Analysis::from_tags).
    pub fn parse(s: &'a str) -> Tag<'a> {
        if let Some(rest) = s.strip_prefix("Der/") {
            return Tag::Der(rest);
        }
        if let Some(rest) = s.strip_prefix("Gram/") {
            return Tag::Gram(rest);
        }
        if let Some(rest) = s.strip_prefix("Err/") {
            return Tag::Err(rest);
        }
        if let Some(rest) = s.strip_prefix("Foc/") {
            return Tag::Foc(rest);
        }
        if let Some(rest) = s.strip_prefix("Cmp/") {
            return Tag::Cmp(rest);
        }
        if let Some(rest) = s.strip_prefix("Sem/") {
            return Tag::Sem(rest);
        }
        if let Some(ex_pos) = s.strip_prefix("Ex/") {
            return match ex_pos.parse::<Pos>() {
                Ok(ex_pos) => Tag::Ex(ex_pos),
                // NOTE: "Ex/TV" (and other non-pos Ex/ tags) become
                // Unknown("TV"), i.e. the "Ex/" is dropped. This is how
                // giellacgparser always did it, and korp-mono output
                // depends on it.
                Err(PosFromStrError::TV | PosFromStrError::Unknown) => Tag::Unknown(ex_pos),
            };
        }
        match s {
            "A" => Tag::Pos(Pos::A),
            "Adp" => Tag::Pos(Pos::Adp),
            "Adv" => Tag::Pos(Pos::Adv),
            "CC" => Tag::Pos(Pos::CC),
            "CLB" => Tag::Pos(Pos::CLB),
            "CS" => Tag::Pos(Pos::CS),
            "Det" => Tag::Pos(Pos::Det),
            "Interj" => Tag::Pos(Pos::Interj),
            "N" => Tag::Pos(Pos::N),
            "Num" => Tag::Pos(Pos::Num),
            "Pcle" => Tag::Pos(Pos::Pcle),
            "Po" => Tag::Pos(Pos::Po),
            "Pr" => Tag::Pos(Pos::Pr),
            "Pron" => Tag::Pos(Pos::Pron),
            "URL" => Tag::Pos(Pos::URL),
            "V" => Tag::Pos(Pos::V),
            "Attr" => Tag::Attr,
            "Arab" => Tag::Arab,
            "Pl" => Tag::Pl,
            "Sg" => Tag::Sg,
            "Indef" => Tag::Indef,
            "Ess" => Tag::Ess,
            "Ill" => Tag::Ill,
            "Loc" => Tag::Loc,
            "Inf" => Tag::Inf,
            "PrfPrc" => Tag::PrfPrc,
            "PrsPrc" => Tag::PrsPrc,
            "Ger" => Tag::Ger,
            "Dem" => Tag::Dem,
            "Neu" => Tag::Neu,
            "Du" => Tag::Du,
            "Actio" => Tag::Actio,
            "Pot" => Tag::Pot,
            "Cond" => Tag::Cond,
            "Imprt" => Tag::Imprt,
            "Ord" => Tag::Ord,
            "IV" => Tag::IV,
            "TV" => Tag::TV,
            "VGen" => Tag::VGen,
            "VAbess" => Tag::VAbess,
            "NomAg" => Tag::NomAg,
            "Ind" => Tag::Ind,
            "Sup" => Tag::Sup,
            "Prs" => Tag::Prs,
            "Prt" => Tag::Prt,
            "Sg1" => Tag::Sg1,
            "Sg2" => Tag::Sg2,
            "Sg3" => Tag::Sg3,
            "Du1" => Tag::Du1,
            "Du2" => Tag::Du2,
            "Du3" => Tag::Du3,
            "Pl1" => Tag::Pl1,
            "Pl2" => Tag::Pl2,
            "Pl3" => Tag::Pl3,
            "ABBR" => Tag::ABBR,
            "ConNeg" => Tag::ConNeg,
            "ConNegII" => Tag::ConNegII,
            "Qst" => Tag::Qst,
            "Ela" => Tag::Ela,
            "Ine" => Tag::Ine,
            "Acr" => Tag::Acr,
            "Acc" => Tag::Acc,
            "Com" => Tag::Com,
            "Nom" => Tag::Nom,
            "Gen" => Tag::Gen,
            "South" => Tag::South,
            "Allegro" => Tag::Allegro,
            "PxDu1" => Tag::PxDu1,
            "PxDu2" => Tag::PxDu2,
            "PxDu3" => Tag::PxDu3,
            "PxPl1" => Tag::PxPl1,
            "PxPl2" => Tag::PxPl2,
            "PxPl3" => Tag::PxPl3,
            "PxSg1" => Tag::PxSg1,
            "PxSg2" => Tag::PxSg2,
            "PxSg3" => Tag::PxSg3,
            _ => Tag::Unknown(s),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrips_through_display() {
        for s in [
            "N",
            "Sg",
            "Nom",
            "Sem/Hum",
            "Der/NomAct",
            "Cmp/SgNom",
            "Err/Orth-a-á",
            "Ex/V",
            "<mv>",
            "PxSg3",
            "URL",
        ] {
            assert_eq!(Tag::parse(s).to_string(), s);
        }
    }

    #[test]
    fn ex_tv_drops_prefix() {
        assert_eq!(Tag::parse("Ex/TV"), Tag::Unknown("TV"));
    }
}
