//! Kaomoji reply templates for unclosed and mismatched brackets.

use serde::{Deserialize, Serialize};

use crate::paren::MatchOutcome;

/// Default kaomoji templates for cleanly unclosed brackets.
pub const DEFAULT_UNCLOSED_FACES: &[&str] = &[
    // Classics from parenbot lineage
    "{close} ○(￣□￣○)",
    "{close} ○(￣^￣○)",
    "{close} (੭ꐦ •̀Д•́ )੭",
    "{close} (╯°□°）╯",
    // Annoyed / exasperated / glaring
    "{close} (ノಠ益ಠ)ノ",
    "{close} (╬▔皿▔)╯",
    "{close} (ง •̀_•́)ง",
    "{close} (¬_¬ )",
    "{close} (￣_￣|||)",
    "{close} ヽ(`Д´)ﾉ",
    "{close} (；￣Д￣)",
    "{close} (；一_一)",
    "{close} ( ˘•ω•˘ )",
    "{close} (っ °Д °;)っ",
    "{close} _(┐「ε:)_",
    "{close} ( ｰ̀εｰ́ )",
    "{close} (눈_눈)",
    "{close} (╬ Ò ‸ Ó)",
    "{close} (ﾒ` ﾛ ´)",
    "{close} (￣ヘ￣)",
    "{close} (＃`Д´)",
    "{close} ( `д´)",
    "{close} (・`ω´・)",
    "{close} ٩(╬ఠ༬ఠ)و",
    "{close} (⇀‸↼‶)",
    "{close} (¬､¬)",
    "{close} (￣ー￣)",
    "{close} (ー_ー)!!",
    "{close} (；¬д¬)",
    "{close} (╬ಠ益ಠ)",
    "{close} (｀Д´*)",
    "{close} (๑•̀д•́๑)",
    "{close} ( º言º)",
    "{close} (▼皿▼#)",
    "{close} (｀ε´)",
    "{close} ( ಠ_ಠ)",
    "{close} (ಠ_ಠ)",
    "{close} (ノД`)",
    "{close} (´-ω-`)",
    "{close} (￣ω￣;)",
    // Shrugging / tired / dutiful helper / cute
    "{close} ╮(￣▽￣)╭",
    "{close} ¯\\_(ツ)_/¯",
    "{close} (´-ι_-｀)",
    "{close} (´･_･`)",
    "{close} (´Д｀)",
    "{close} (-_-;)",
    "{close} (゜-゜)",
    "{close} (°_°)",
    "{close} (｡•́︿•̀｡)",
    "{close} (´；ω；`)",
    "{close} (っ˘̩╭╮˘̩)っ",
    "{close} ʕ•̀ω•́ʔ✧",
    "{close} (๑•̀ㅂ•́)و✧",
    "{close} ( •̀ ω •́ )y",
    "{close} (￣^￣)ゞ",
    "{close} (つд⊂)",
    "{close} (つ﹏<)･ﾟ｡",
    "{close} (｡•́_•̀｡)",
    "{close} (´・ω・`)",
    "{close} (´･ω･`)",
    "{close} (o_O)",
    "{close} (⊙_⊙;)",
    "{close} (・_・;)",
    "{close} (￣▽￣;)",
    "{close} (；´∀｀)",
    "{close} (´∀｀;)",
    "{close} ┐(￣ヘ￣)┌",
    "{close} ┐(´д｀)┌",
    "{close} ╮(╯_╰)╭",
    "{close} (っ´ω`c)",
    "{close} (ง'̀-'́)ง",
    "{close} ( •̀_•́ )",
    "{close} (๑¯ω¯๑)",
    "{close} ( ﾟдﾟ)",
    "{close} (°ー°〃)",
    "{close} (´_ゝ`)",
    "{close} (¬_¬\")",
    "{close} (；ﾟДﾟ)",
    "{close} (ﾟДﾟ;)",
    "{close} (っ´▽`)っ",
    "{close} (*´Д｀*)",
    "{close} ヾ(`Д´*)ノ",
];

/// Default kaomoji templates for mismatched or interleaved brackets.
pub const DEFAULT_MISMATCHED_FACES: &[&str] = &[
    "(╯°□°）╯ {close}",
    "(੭ꐦ •̀Д•́ )੭ {close}",
    "(ノಠ益ಠ)ノ彡 {close}",
    "(╯°Д°)╯︵ {close}",
    "(╬ಠ益ಠ) {close}",
    "ヽ( `д´*)ノ {close}",
    "(┛◉Д◉)┛彡 {close}",
    "(ノ｀Д´)ノ彡 {close}",
    "(╯‵□′)╯︵ {close}",
    "(┛✧Д✧))┛彡 {close}",
    "(ノ#-_-)ノ {close}",
    "┻━┻ ︵ヽ(`Д´)ﾉ︵ {close}",
    "(っ'-')╮=͟͟͞͞ {close}",
    "(╬ Ò ‸ Ó) {close}",
    "٩(╬ఠ༬ఠ)و {close}",
    "(ﾒ` ﾛ ´) {close}",
    "(＃`Д´) {close}",
    "(；￣Д￣) {close}",
    "(￣□￣;)!! {close}",
    "Σ(°△°|||) {close}",
    "(╯°益°)╯彡 {close}",
    "(ノ°Д°）ノ︵ {close}",
    "(┛ಠ_ಠ)┛彡 {close}",
    "(╯°A°)╯︵ {close}",
    "ヽ(#`Д´)ﾉ {close}",
    "(╬▔皿▔)╯ {close}",
    "ヾ(｡｀Д´｡)ﾉ {close}",
    "(｀皿´) {close}",
    "Σ(ﾟДﾟ|||) {close}",
    "( ºΔº ) {close}",
    "ヽ(ｏ`皿′ｏ)ﾉ {close}",
    "(┛❍ᴥ❍)┛彡 {close}",
    "(╯°□°)╯︵ ┻━┻ {close}",
    "┬─┬ノ( º _ ºノ) {close}",
    "(ノ_<。) {close}",
];

/// Configurable kaomoji pools. Each template uses `{close}` as the placeholder.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct FaceConfig {
    pub unclosed: Vec<String>,
    pub mismatched: Vec<String>,
}

impl Default for FaceConfig {
    fn default() -> Self {
        Self {
            unclosed: DEFAULT_UNCLOSED_FACES
                .iter()
                .map(|s| (*s).to_string())
                .collect(),
            mismatched: DEFAULT_MISMATCHED_FACES
                .iter()
                .map(|s| (*s).to_string())
                .collect(),
        }
    }
}

impl FaceConfig {
    /// Format a reply for `outcome` by picking a random template from the matching pool.
    pub fn format_random(&self, outcome: &MatchOutcome) -> Option<String> {
        let (pool, closing) = match outcome {
            MatchOutcome::Balanced => return None,
            MatchOutcome::Unclosed { closing } => (&self.unclosed, closing),
            MatchOutcome::Mismatched { closing } => (&self.mismatched, closing),
        };
        if pool.is_empty() {
            return Some(format!("{closing} ○(￣□￣○)"));
        }
        let idx = fastrand::usize(..pool.len());
        Some(render_template(&pool[idx], closing))
    }
}

fn render_template(template: &str, closing: &str) -> String {
    if template.contains("{close}") {
        template.replace("{close}", closing)
    } else {
        format!("{closing} {template}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_pools_include_classic_and_requested_faces() {
        let faces = FaceConfig::default();
        assert!(faces.unclosed.len() >= 80);
        assert!(faces.mismatched.len() >= 30);
        assert!(faces.unclosed.iter().all(|f| f.contains("{close}")));
        assert!(faces.mismatched.iter().all(|f| f.contains("{close}")));
        assert!(faces.unclosed.iter().any(|f| f.contains("○(￣□￣○)")));
        assert!(faces.unclosed.iter().any(|f| f.contains("(੭ꐦ •̀Д•́ )੭")));
        assert!(faces.mismatched.iter().any(|f| f.contains("(╯°□°）╯")));
        assert!(faces.mismatched.iter().any(|f| f.contains("(੭ꐦ •̀Д•́ )੭")));
    }

    #[test]
    fn format_random_substitutes_closing_brackets() {
        let faces = FaceConfig {
            unclosed: vec!["{close} (੭ꐦ •̀Д•́ )੭".into()],
            mismatched: vec!["(╯°□°）╯ {close}".into()],
        };
        assert_eq!(
            faces.format_random(&MatchOutcome::Unclosed {
                closing: "）".into()
            }),
            Some("） (੭ꐦ •̀Д•́ )੭".into())
        );
        assert_eq!(
            faces.format_random(&MatchOutcome::Mismatched {
                closing: ")".into()
            }),
            Some("(╯°□°）╯ )".into())
        );
        assert_eq!(faces.format_random(&MatchOutcome::Balanced), None);
    }
}
