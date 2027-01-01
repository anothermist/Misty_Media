//! Decisions are FFmpeg stream indices, never row numbers or player IDs.
use crate::media::Track;
use serde::{Deserialize, Serialize};

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    #[default]
    Full,
    Forced,
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sdh {
    #[default]
    Either,
    Prefer,
    Avoid,
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fallback {
    #[default]
    Off,
    Player,
}

#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Subtitles {
    pub enabled: bool,
    pub languages: Vec<String>,
    pub style: Style,
    pub sdh: Sdh,
    pub fallback: Fallback,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Audio {
    pub enabled: bool,
    pub languages: Vec<String>,
    pub title: String,
    pub skip_commentary: bool,
    pub skip_description: bool,
    pub fallback_default: bool,
}
impl Default for Audio {
    fn default() -> Self {
        Self {
            enabled: false,
            languages: vec![],
            title: String::new(),
            skip_commentary: true,
            skip_description: true,
            fallback_default: true,
        }
    }
}

// Language code aliases from ISO 639-2. Preserve raw tags on the track.
fn language(tag: &str) -> String {
    let key = tag
        .trim()
        .split(['-', '_'])
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    match key.as_str() {
        "" | "und" | "unknown" => "und".into(),
        "aa" => "aar".into(),
        "ab" => "abk".into(),
        "af" => "afr".into(),
        "ak" => "aka".into(),
        "am" => "amh".into(),
        "ar" => "ara".into(),
        "an" => "arg".into(),
        "as" => "asm".into(),
        "av" => "ava".into(),
        "ae" => "ave".into(),
        "ay" => "aym".into(),
        "az" => "aze".into(),
        "ba" => "bak".into(),
        "bm" => "bam".into(),
        "be" => "bel".into(),
        "bn" => "ben".into(),
        "bh" => "bih".into(),
        "bi" => "bis".into(),
        "bo" | "tib" => "bod".into(),
        "bs" => "bos".into(),
        "br" => "bre".into(),
        "bg" => "bul".into(),
        "ca" => "cat".into(),
        "cs" | "cze" => "ces".into(),
        "ch" => "cha".into(),
        "ce" => "che".into(),
        "cu" => "chu".into(),
        "cv" => "chv".into(),
        "kw" => "cor".into(),
        "co" => "cos".into(),
        "cr" => "cre".into(),
        "cy" | "wel" => "cym".into(),
        "da" => "dan".into(),
        "de" | "ger" => "deu".into(),
        "dv" => "div".into(),
        "dz" => "dzo".into(),
        "el" | "gre" => "ell".into(),
        "en" => "eng".into(),
        "eo" => "epo".into(),
        "et" => "est".into(),
        "eu" | "baq" => "eus".into(),
        "ee" => "ewe".into(),
        "fo" => "fao".into(),
        "fa" | "per" => "fas".into(),
        "fj" => "fij".into(),
        "fi" => "fin".into(),
        "fr" | "fre" => "fra".into(),
        "fy" => "fry".into(),
        "ff" => "ful".into(),
        "gd" => "gla".into(),
        "ga" => "gle".into(),
        "gl" => "glg".into(),
        "gv" => "glv".into(),
        "gn" => "grn".into(),
        "gu" => "guj".into(),
        "ht" => "hat".into(),
        "ha" => "hau".into(),
        "he" => "heb".into(),
        "hz" => "her".into(),
        "hi" => "hin".into(),
        "ho" => "hmo".into(),
        "hr" => "hrv".into(),
        "hu" => "hun".into(),
        "hy" | "arm" => "hye".into(),
        "ig" => "ibo".into(),
        "io" => "ido".into(),
        "ii" => "iii".into(),
        "iu" => "iku".into(),
        "ie" => "ile".into(),
        "ia" => "ina".into(),
        "id" => "ind".into(),
        "ik" => "ipk".into(),
        "is" | "ice" => "isl".into(),
        "it" => "ita".into(),
        "jv" => "jav".into(),
        "ja" => "jpn".into(),
        "kl" => "kal".into(),
        "kn" => "kan".into(),
        "ks" => "kas".into(),
        "ka" | "geo" => "kat".into(),
        "kr" => "kau".into(),
        "kk" => "kaz".into(),
        "km" => "khm".into(),
        "ki" => "kik".into(),
        "rw" => "kin".into(),
        "ky" => "kir".into(),
        "kv" => "kom".into(),
        "kg" => "kon".into(),
        "ko" => "kor".into(),
        "kj" => "kua".into(),
        "ku" => "kur".into(),
        "lo" => "lao".into(),
        "la" => "lat".into(),
        "lv" => "lav".into(),
        "li" => "lim".into(),
        "ln" => "lin".into(),
        "lt" => "lit".into(),
        "lb" => "ltz".into(),
        "lu" => "lub".into(),
        "lg" => "lug".into(),
        "mh" => "mah".into(),
        "ml" => "mal".into(),
        "mr" => "mar".into(),
        "mk" | "mac" => "mkd".into(),
        "mg" => "mlg".into(),
        "mt" => "mlt".into(),
        "mn" => "mon".into(),
        "mi" | "mao" => "mri".into(),
        "ms" | "may" => "msa".into(),
        "my" | "bur" => "mya".into(),
        "na" => "nau".into(),
        "nv" => "nav".into(),
        "nr" => "nbl".into(),
        "nd" => "nde".into(),
        "ng" => "ndo".into(),
        "ne" => "nep".into(),
        "nl" | "dut" => "nld".into(),
        "nn" => "nno".into(),
        "nb" => "nob".into(),
        "no" => "nor".into(),
        "ny" => "nya".into(),
        "oc" => "oci".into(),
        "oj" => "oji".into(),
        "or" => "ori".into(),
        "om" => "orm".into(),
        "os" => "oss".into(),
        "pa" => "pan".into(),
        "pi" => "pli".into(),
        "pl" => "pol".into(),
        "pt" => "por".into(),
        "ps" => "pus".into(),
        "qu" => "que".into(),
        "rm" => "roh".into(),
        "ro" | "rum" => "ron".into(),
        "rn" => "run".into(),
        "ru" => "rus".into(),
        "sg" => "sag".into(),
        "sa" => "san".into(),
        "si" => "sin".into(),
        "sk" | "slo" => "slk".into(),
        "sl" => "slv".into(),
        "se" => "sme".into(),
        "sm" => "smo".into(),
        "sn" => "sna".into(),
        "sd" => "snd".into(),
        "so" => "som".into(),
        "st" => "sot".into(),
        "es" => "spa".into(),
        "sq" | "alb" => "sqi".into(),
        "sc" => "srd".into(),
        "sr" => "srp".into(),
        "ss" => "ssw".into(),
        "su" => "sun".into(),
        "sw" => "swa".into(),
        "sv" => "swe".into(),
        "ty" => "tah".into(),
        "ta" => "tam".into(),
        "tt" => "tat".into(),
        "te" => "tel".into(),
        "tg" => "tgk".into(),
        "tl" => "tgl".into(),
        "th" => "tha".into(),
        "ti" => "tir".into(),
        "to" => "ton".into(),
        "tn" => "tsn".into(),
        "ts" => "tso".into(),
        "tk" => "tuk".into(),
        "tr" => "tur".into(),
        "tw" => "twi".into(),
        "ug" => "uig".into(),
        "uk" => "ukr".into(),
        "ur" => "urd".into(),
        "uz" => "uzb".into(),
        "ve" => "ven".into(),
        "vi" => "vie".into(),
        "vo" => "vol".into(),
        "wa" => "wln".into(),
        "wo" => "wol".into(),
        "xh" => "xho".into(),
        "yi" => "yid".into(),
        "yo" => "yor".into(),
        "za" => "zha".into(),
        "zh" | "chi" => "zho".into(),
        "zu" => "zul".into(),
        _ => key,
    }
}

pub fn languages(text: &str) -> Result<Vec<String>, String> {
    let mut result = Vec::new();
    for part in text
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|s| !s.is_empty())
    {
        let mut segments = part.split(['-', '_']);
        let base = segments.next().unwrap_or_default();
        if !(2..=3).contains(&base.len())
            || !base.bytes().all(|b| b.is_ascii_alphabetic())
            || segments.any(|s| {
                s.is_empty() || s.len() > 8 || !s.bytes().all(|b| b.is_ascii_alphanumeric())
            })
        {
            return Err("Use language codes such as rus, ukr, eng or en-US.".into());
        }
        let lang = language(part);
        if !result.contains(&lang) {
            result.push(lang);
        }
    }
    Ok(result)
}

#[derive(Debug, PartialEq, Eq)]
pub struct Decision {
    pub index: i32,
    pub reason: String,
}
fn result(index: i32, reason: &str) -> Decision {
    Decision {
        index,
        reason: reason.to_owned(),
    }
}
fn player() -> Decision {
    result(-1, "Player default")
}
fn chosen(t: &Track, row: usize, reason: &str) -> Decision {
    Decision {
        index: t.index.unwrap() as i32,
        reason: format!("#{}  ·  {}", row + 1, reason),
    }
}
fn rank(preferred: &[String], t: &Track) -> Option<usize> {
    if preferred.is_empty() {
        return Some(0);
    }
    let code = language(&t.language);
    preferred.iter().position(|v| language(v) == code)
}
fn candidates(tracks: &[Track], sub: bool) -> impl Iterator<Item = (usize, &Track)> {
    tracks
        .iter()
        .filter(move |t| t.sub == sub)
        .enumerate()
        .filter(|(_, t)| {
            t.index
                .is_some_and(|id| (0..=i32::MAX as i64).contains(&id))
        })
}

// Classify whole words, not substrings such as "forceful". Missing flags
// mean unknown. Conflicting style evidence is never a positive match.
fn has(title: &str, words: &[&str]) -> bool {
    title
        .split(|c: char| !c.is_alphanumeric())
        .any(|w| words.contains(&w))
}

fn title_style(title: &str) -> Option<(bool, bool)> {
    let title = title.to_lowercase();
    let normalized = title
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    let title_forced = has(
        &title,
        &[
            "forced",
            "форсированные",
            "форсированная",
            "форс",
            "принудительные",
            "примусові",
            "форсовані",
            "forcés",
            "forzados",
            "erzwungen",
        ],
    ) || normalized
        .split_whitespace()
        .zip(normalized.split_whitespace().skip(1))
        .any(|pair| {
            matches!(
                pair,
                ("signs", "only") | ("только", "надписи") | ("тільки", "написи")
            )
        });
    let full = has(
        &title,
        &[
            "full",
            "complete",
            "полные",
            "полная",
            "полный",
            "повні",
            "повна",
            "complets",
            "completos",
            "vollständig",
        ],
    );
    if normalized.contains("not forced")
        || normalized.contains("non forced")
        || normalized.contains("not full")
    {
        return None;
    }
    Some((full, title_forced))
}

fn style(t: &Track) -> Option<(Style, String)> {
    let (full, forced) = title_style(&t.title)?;
    let (other_full, other_forced) = title_style(&t.evidence.alternate_title)?;
    let source = if full || forced {
        t.evidence.title_source
    } else {
        "MediaInfo"
    };
    match (
        full || other_full,
        t.evidence.forced || forced || other_forced,
    ) {
        (true, false) => Some((Style::Full, format!("Full · {source} title"))),
        (false, true) if t.evidence.forced => Some((
            Style::Forced,
            format!("Forced · {} flag", t.evidence.forced_source),
        )),
        (false, true) => Some((Style::Forced, format!("Forced · {source} title"))),
        _ => None,
    }
}

pub fn subtitle(tracks: &[Track], pref: &Subtitles) -> Decision {
    if !pref.enabled {
        return player();
    }
    candidates(tracks, true)
        .filter_map(|(i, t)| {
            let (kind, reason) = style(t)?;
            if kind != pref.style {
                return None;
            }
            let sdh = t.evidence.sdh || has(&t.title.to_lowercase(), &["sdh", "hoh"]);
            let penalty = match pref.sdh {
                Sdh::Either => false,
                Sdh::Prefer => !sdh,
                Sdh::Avoid => sdh,
            };
            Some((
                (rank(&pref.languages, t)?, penalty, !t.evidence.default, i),
                chosen(t, i, &reason),
            ))
        })
        .min_by_key(|(key, _)| *key)
        .map(|(_, decision)| decision)
        .unwrap_or_else(|| match pref.fallback {
            Fallback::Player => result(-1, "No match · player default"),
            Fallback::Off => result(-2, "No match · Off"),
        })
}

pub fn audio(tracks: &[Track], pref: &Audio) -> Decision {
    if !pref.enabled {
        return player();
    }
    let title = pref.title.trim().to_lowercase();
    candidates(tracks, false)
        .filter_map(|(i, t)| {
            let name = t.title.to_lowercase();
            if pref.skip_commentary
                && (t.evidence.commentary
                    || has(
                        &name,
                        &[
                            "commentary",
                            "commentaries",
                            "комментарии",
                            "комментарий",
                            "коментарі",
                        ],
                    ))
            {
                return None;
            }
            if pref.skip_description
                && (t.evidence.description
                    || name.contains("audio description")
                    || has(
                        &name,
                        &[
                            "descriptive",
                            "тифлокомментарий",
                            "тифлокомментарии",
                            "аудиодескрипция",
                            "аудіодескрипція",
                        ],
                    ))
            {
                return None;
            }
            let lang = rank(&pref.languages, t);
            if lang.is_none() && !(pref.fallback_default && t.evidence.default) {
                return None;
            }
            let studio = !title.is_empty() && name.contains(&title);
            let reason = if lang.is_none() {
                "Default fallback"
            } else if studio {
                "Preferred title"
            } else if !pref.languages.is_empty() {
                "Preferred language"
            } else if t.evidence.default {
                "Default flag"
            } else {
                "Stream order"
            };
            Some((
                (lang.unwrap_or(usize::MAX), !studio, !t.evidence.default, i),
                chosen(t, i, reason),
            ))
        })
        .min_by_key(|(key, _)| *key)
        .map(|(_, decision)| decision)
        .unwrap_or_else(|| result(-1, "No match · player default"))
}
