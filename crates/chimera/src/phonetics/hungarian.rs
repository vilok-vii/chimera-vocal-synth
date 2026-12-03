//! Hungarian spelling → the existing inventory (no new sounds), for Speak and for sung lyrics.
//!
//! Hungarian is written almost as it is said, so there is no dictionary: the letters (and the
//! digraphs cs dz dzs gy ly ny sz ty zs) are the sounds. A doubled letter is a long consonant
//! (`itt`, `hosszú`: the doubled digraph is written once with its first letter doubled), an acute
//! or double acute marks a long vowel (á é í ó ő ú ű). Stress is always on a word's first
//! syllable and vowels never reduce.
//!
//! Inside a word the front end applies the sound rules a reader applies without thinking:
//! voicing spreads backwards through an obstruent cluster (`kalapban` → b, `népdal` → b; `v` takes
//! part but starts nothing, `h` devoices), `t d` + `j` and the other palatal mergers (`látja` →
//! [laːcːɒ], `hagyja` → [hɒɟːɒ]), `t d` + `s sz` merge into one long affricate (`barátság` →
//! [tʃː], `látszik` → [tsː]), `n` takes the place of a following labial or velar (`színpad` →
//! [m], `munka` → [ŋ]), and a word-final `h` after a vowel is silent (`méh`, `cseh`).
//!
//! Approximations: `a` is the rounded open back [ɒ] and `á` is [aː]; short `e` is [ɛ], long `é`
//! [eː]. A single `r` is one tap (the trill held the tip near the ridge long enough to stop the
//! voicing, as in Russian), a doubled `rr` the trill. Rules do not cross word boundaries.
//! Vowel length shows in speech (an explicit duration); a sung vowel lasts its note.

use super::english::Phrase;
use super::inventory::phoneme;
use super::syllables::FrontEnd;
use super::{Intonation, Segment, Syllable};
use crate::anatomy::human::BodyMix;

/// A letter Hungarian spelling uses (the Latin alphabet with its accented vowels), either case.
pub fn is_letter(c: char) -> bool {
	c.is_ascii_alphabetic() || "áéíóöőúüűÁÉÍÓÖŐÚÜŰ".contains(c) || "ôõûÔÕÛäÄ".contains(c)
}

/// A combining mark someone typed after a vowel (acute, diaeresis, double acute).
fn is_mark(c: char) -> bool {
	matches!(c, '\u{301}' | '\u{308}' | '\u{30B}')
}

/// Lowercase, with decomposed accents composed and the look-alike letters keyboards produce
/// (ô õ for ő, û for ű) read as Hungarian's.
fn normalize(word: &str) -> String {
	let mut out = String::with_capacity(word.len());
	for c in word.chars().flat_map(char::to_lowercase) {
		let composed = match (out.chars().last(), c) {
			(Some(v), '\u{301}') => match v { 'a' => Some('á'), 'e' => Some('é'), 'i' => Some('í'), 'o' => Some('ó'), 'u' => Some('ú'), 'ö' => Some('ő'), 'ü' => Some('ű'), _ => None },
			(Some(v), '\u{308}') => match v { 'o' => Some('ö'), 'u' => Some('ü'), _ => None },
			(Some(v), '\u{30B}') => match v { 'o' | 'ö' => Some('ő'), 'u' | 'ü' => Some('ű'), _ => None },
			_ => None,
		};
		if let Some(k) = composed {
			out.pop();
			out.push(k);
			continue;
		}
		if is_mark(c) {
			continue;
		}
		out.push(match c {
			'ô' | 'õ' => 'ő',
			'û' => 'ű',
			'ä' => 'e',
			_ => c,
		});
	}
	out
}

/// A vowel letter → its IPA and whether it is long.
fn vowel(c: char) -> Option<(&'static str, bool)> {
	Some(match c {
		'a' => ("ɒ", false),
		'á' => ("a", true),
		'e' => ("ɛ", false),
		'é' => ("e", true),
		'i' | 'y' => ("i", false),
		'í' => ("i", true),
		'o' => ("o", false),
		'ó' => ("o", true),
		'ö' => ("ø", false),
		'ő' => ("ø", true),
		'u' => ("u", false),
		'ú' => ("u", true),
		'ü' => ("y", false),
		'ű' => ("y", true),
		_ => return None,
	})
}

/// Consonant spellings, longest first.
#[rustfmt::skip]
const CONSONANTS: &[(&str, &str)] = &[
	("dzs", "dʒ"),
	("cs", "tʃ"), ("dz", "dz"), ("gy", "ɟ"), ("ly", "j"), ("ny", "ɲ"), ("sz", "s"), ("ty", "c"), ("zs", "ʒ"),
	("ch", "x"), ("ck", "k"),
	("b", "b"), ("c", "ts"), ("d", "d"), ("f", "f"), ("g", "g"), ("h", "h"), ("j", "j"), ("k", "k"),
	("l", "l"), ("m", "m"), ("n", "n"), ("p", "p"), ("q", "k"), ("r", "ɾ"), ("s", "ʃ"), ("t", "t"),
	("v", "v"), ("w", "v"), ("x", "ks"), ("z", "z"),
];

/// One letter or digraph of a word, with the sound it stands for.
#[derive(Clone, Debug)]
struct Unit {
	/// the spelling it came from (empty for the second half of a merged pair)
	text: String,
	/// IPA, empty when silent; `ks` for x
	ipa: String,
	long: bool,
	vowel: bool,
}

fn units(word: &str) -> Vec<Unit> {
	let w: Vec<char> = word.chars().filter(|c| is_letter(*c)).collect();
	let mut out: Vec<Unit> = Vec::new();
	let mut i = 0;
	while i < w.len() {
		if let Some((ipa, long)) = vowel(w[i]) {
			// y after a consonant digraph's letter is part of it (handled below); alone it is i
			out.push(Unit { text: w[i].to_string(), ipa: ipa.into(), long, vowel: true });
			i += 1;
			continue;
		}
		let rest: String = w[i..].iter().collect();
		// a doubled consonant: the letter twice (tt), or a digraph with its first letter doubled
		// (ssz, ggy, nny, ccs); dzs doubles as ddzs
		let doubled = w.get(i + 1) == Some(&w[i]) && {
			let after: String = w[i + 1..].iter().collect();
			CONSONANTS.iter().any(|(sp, _)| after.starts_with(sp) && sp.starts_with(w[i]))
		};
		let from = if doubled { i + 1 } else { i };
		let tail: String = w[from..].iter().collect();
		let Some((sp, ipa)) = CONSONANTS.iter().find(|(sp, _)| tail.starts_with(sp)) else {
			i += 1; // a letter with no sound of its own
			continue;
		};
		let len = from - i + sp.chars().count();
		let ipa = if doubled && *ipa == "ɾ" { "r" } else { ipa };
		out.push(Unit { text: rest.chars().take(len).collect(), ipa: ipa.into(), long: doubled, vowel: false });
		i += len;
	}
	out
}

fn voiceless_of(s: &str) -> Option<&'static str> {
	Some(match s { "b" => "p", "d" => "t", "g" => "k", "ɟ" => "c", "v" => "f", "z" => "s", "ʒ" => "ʃ", "dz" => "ts", "dʒ" => "tʃ", _ => return None })
}
fn voiced_of(s: &str) -> Option<&'static str> {
	Some(match s { "p" => "b", "t" => "d", "k" => "g", "c" => "ɟ", "f" => "v", "s" => "z", "ʃ" => "ʒ", "ts" => "dz", "tʃ" => "dʒ", _ => return None })
}
/// An obstruent that makes the one before it voiced (v does not)
fn voices(s: &str) -> bool {
	matches!(s, "b" | "d" | "g" | "ɟ" | "z" | "ʒ" | "dz" | "dʒ")
}
/// An obstruent that makes the one before it voiceless (h does too)
fn devoices(s: &str) -> bool {
	matches!(s, "p" | "t" | "k" | "c" | "f" | "s" | "ʃ" | "ts" | "tʃ" | "h" | "x" | "ks")
}

/// The sound rules inside a word (see the module docs).
fn assimilate(u: &mut [Unit]) {
	let n = u.len();
	// word-final h after a vowel is silent
	if n >= 2 && u[n - 1].ipa == "h" && !u[n - 1].long && u[n - 2].vowel {
		u[n - 1].ipa.clear();
	}
	for i in 0..n.saturating_sub(1) {
		if u[i].vowel || u[i + 1].vowel || u[i].ipa.is_empty() {
			continue;
		}
		let (a, b) = (u[i].ipa.clone(), u[i + 1].ipa.clone());
		// a consonant + j merge into one long consonant: látja, hagyja, hányja, tolja, mossa
		// (written with j: kössjön is rare), hozza
		let palatal = match (a.as_str(), b.as_str()) {
			("t" | "c", "j") => Some("c"),
			("d" | "ɟ", "j") => Some("ɟ"),
			("n" | "ɲ", "j") => Some("ɲ"),
			("l", "j") => Some("j"),
			("s", "j") => Some("s"),
			("z", "j") => Some("z"),
			("ʃ", "j") => Some("ʃ"),
			_ => None,
		};
		// t d + s sz: barátság, látszik, vadság
		let affricate = match (a.as_str(), b.as_str()) {
			("t" | "d", "ʃ") => Some("tʃ"),
			("t" | "d", "s") => Some("ts"),
			_ => None,
		};
		if let Some(m) = palatal.or(affricate) {
			u[i].ipa.clear();
			u[i + 1].ipa = m.into();
			u[i + 1].long = true;
			continue;
		}
		// n takes the place of what follows: színpad, különböző, munka, angol
		if a == "n" {
			match b.chars().next() {
				Some('p' | 'b' | 'm') => u[i].ipa = "m".into(),
				Some('k' | 'g') => u[i].ipa = "ŋ".into(),
				_ => {}
			}
		}
	}
	// voicing spreads backwards through an obstruent cluster from its last member
	for i in (0..n.saturating_sub(1)).rev() {
		if u[i].vowel || u[i].ipa.is_empty() {
			continue;
		}
		let Some(next) = u[i + 1..].iter().find(|x| !x.ipa.is_empty()) else { continue };
		if next.vowel {
			continue;
		}
		let next = next.ipa.clone();
		let first_of_next = if next == "ks" { "k".to_string() } else { next };
		if voices(&first_of_next) {
			if let Some(v) = voiced_of(&u[i].ipa) {
				u[i].ipa = v.into();
			}
		} else if devoices(&first_of_next) {
			if let Some(v) = voiceless_of(&u[i].ipa) {
				u[i].ipa = v.into();
			}
		}
	}
}

/// A consonant held as long as Hungarian holds a doubled one.
fn long_consonant(ipa: &str) -> Segment {
	Segment { dur: phoneme(ipa, BodyMix::MALE).map(|p| p.dur * 1.7), ..Segment::new(ipa) }
}

/// Vowel lengths in speech (s): short, long. The duration rules are English's (Klatt), which
/// shorten unstressed vowels toward reduction; Hungarian's never reduce, and length is a
/// contrast (`kor` age, `kór` disease), so each vowel brings its own.
const SHORT: f64 = 0.085;
const LONG: f64 = 0.17;

/// The segments of one unit.
fn unit_segments(u: &Unit, first_vowel: bool, speech: bool) -> Vec<Segment> {
	if u.ipa.is_empty() {
		return Vec::new();
	}
	if u.vowel {
		let dur = speech.then_some(if u.long { LONG } else { SHORT });
		return vec![Segment { stress: Some(u8::from(first_vowel)), dur, ..Segment::new(&u.ipa) }];
	}
	if u.ipa == "ks" {
		return vec![Segment::new("k"), Segment::new("s")];
	}
	vec![if u.long { long_consonant(&u.ipa) } else { Segment::new(&u.ipa) }]
}

fn word_units(word: &str) -> Vec<Unit> {
	let mut u = units(&normalize(word));
	assimilate(&mut u);
	u
}

/// One word → segments with stress on its first vowel. `speech`: vowels get their length.
pub fn word(input: &str, speech: bool) -> Vec<Segment> {
	let mut out = Vec::new();
	for part in input.split('-').filter(|p| !p.is_empty()) {
		let mut first = true;
		for u in word_units(part) {
			out.extend(unit_segments(&u, u.vowel && first, speech));
			first &= !u.vowel;
		}
	}
	out
}

/// One word → its sung syllables. Of the consonants between two vowels the last starts the next
/// syllable, the rest close the one before (al-ma, ab-lak, temp-lom), as Hungarian hyphenates;
/// the spelling is split the same way, so a digraph or a doubled letter is never cut.
fn syllables(part: &str) -> Vec<Syllable> {
	let u = word_units(part);
	let vowels: Vec<usize> = (0..u.len()).filter(|&i| u[i].vowel).collect();
	if vowels.is_empty() {
		return Vec::new();
	}
	// where each syllable's units start
	let mut starts = vec![0];
	for w in vowels.windows(2) {
		let sounding: Vec<usize> = (w[0] + 1..w[1]).filter(|&k| !u[k].ipa.is_empty()).collect();
		starts.push(sounding.last().copied().unwrap_or(w[1]).min(w[1]));
	}
	starts.push(u.len());
	let mut out = Vec::new();
	for (k, &v) in vowels.iter().enumerate() {
		let (a, b) = (starts[k], starts[k + 1]);
		let segs = |r: std::ops::Range<usize>| -> Vec<Segment> { r.flat_map(|i| unit_segments(&u[i], false, false)).collect() };
		let text: String = u[a..b].iter().map(|x| x.text.as_str()).collect();
		let mut nucleus = unit_segments(&u[v], k == 0, false).remove(0);
		nucleus.dur = None;
		out.push(Syllable { text, onset: segs(a..v), nucleus, coda: segs(v + 1..b), ..Default::default() });
	}
	// the word's spelling as typed (capitals, accents written apart) shows on the notes
	restore_case(part, &mut out);
	out
}

/// Put the typed letters back on the syllables' text (it was built from the normalised word).
fn restore_case(typed: &str, syls: &mut [Syllable]) {
	// accents typed apart were composed: the normalised spelling is the better one to show
	if typed.chars().any(is_mark) {
		return;
	}
	let typed: Vec<char> = typed.chars().filter(|c| is_letter(*c)).collect();
	let total: usize = syls.iter().map(|s| s.text.chars().count()).sum();
	if typed.len() != total {
		return;
	}
	let mut at = 0;
	for s in syls.iter_mut() {
		let n = s.text.chars().count();
		s.text = typed[at..at + n].iter().collect();
		at += n;
	}
}

/// The Hungarian front end for sung lyrics: Latin-script words, Hungarian spelling.
pub struct Hungarian;

impl FrontEnd for Hungarian {
	fn starts(&self, c: char) -> bool {
		is_letter(c)
	}
	fn continues(&self, c: char) -> bool {
		is_letter(c) || is_mark(c) || c == '-'
	}
	fn word(&self, tok: &str) -> Vec<Syllable> {
		// typed hyphens split syllables or words; each part is read on its own
		tok.split('-').filter(|p| !p.is_empty()).flat_map(syllables).collect()
	}
}

// ---------------------------------------------------------------- speech

fn is_phrase_punct(c: char) -> bool {
	matches!(c, '.' | '!' | '?' | ';' | ':' | ',' | '\n')
}

#[rustfmt::skip]
const ONES: [&str; 10] = ["", "egy", "kettő", "három", "négy", "öt", "hat", "hét", "nyolc", "kilenc"];
#[rustfmt::skip]
const TENS: [&str; 10] = ["", "tíz", "húsz", "harminc", "negyven", "ötven", "hatvan", "hetven", "nyolcvan", "kilencven"];

/// 1..=999 in words; `two` is how a final 2 is said (kettő alone, két before ezer).
fn below_thousand(n: u64, two: &str) -> String {
	let (h, t, o) = (n / 100, n / 10 % 10, n % 10);
	let mut s = String::new();
	if h > 0 {
		s += match h { 1 => "", 2 => "két", _ => ONES[h as usize] };
		s += "száz";
	}
	if t > 0 {
		s += match (t, o) { (1, 0) => "tíz", (1, _) => "tizen", (2, 0) => "húsz", (2, _) => "huszon", _ => TENS[t as usize] };
	}
	if o > 0 {
		s += if o == 2 { two } else { ONES[o as usize] };
	}
	s
}

/// A number in Hungarian words (up to 999 999 999; larger ones are read digit by digit).
pub fn number_words(n: u64) -> String {
	if n == 0 {
		return "nulla".into();
	}
	if n >= 1_000_000_000 {
		return n.to_string().chars().map(|d| number_words(d.to_digit(10).unwrap_or(0) as u64)).collect::<Vec<_>>().join(" ");
	}
	let (m, k, r) = (n / 1_000_000, n / 1000 % 1000, n % 1000);
	let mut parts = Vec::new();
	if m > 0 {
		parts.push(format!("{}millió", below_thousand(m, "két")));
	}
	if k > 0 {
		parts.push(format!("{}ezer", if k == 1 { String::new() } else { below_thousand(k, "két") }));
	}
	if r > 0 {
		parts.push(below_thousand(r, "kettő"));
	}
	parts.join(" ")
}

/// Hungarian text → phrases for Speak: split at punctuation, each word read by its spelling,
/// numbers said in words. A question ends rising.
pub fn to_phrases(text: &str) -> Vec<Phrase> {
	let mut phrases = Vec::new();
	let mut words: Vec<String> = Vec::new();
	let mut cur = String::new();
	let mut digits = String::new();
	let flush_word = |cur: &mut String, digits: &mut String, words: &mut Vec<String>| {
		if !digits.is_empty() {
			let n: u64 = digits.parse().unwrap_or(0);
			words.extend(number_words(n).split(' ').map(str::to_string));
			digits.clear();
		}
		if !cur.is_empty() {
			words.push(std::mem::take(cur));
		}
	};
	let mut flush_phrase = |delim: char, words: &mut Vec<String>| {
		let mut segs: Vec<Segment> = Vec::new();
		let mut said = Vec::new();
		for w in words.drain(..) {
			let mut ws = word(&w, true);
			let Some(last) = ws.last_mut() else { continue };
			last.word_end = Some(true);
			segs.append(&mut ws);
			said.push(w);
		}
		if segs.is_empty() {
			return;
		}
		// the phrase's last vowel is drawn out, as the duration rules do for English
		if let Some(v) = segs.iter_mut().rev().find(|s| s.stress.is_some()) {
			v.dur = v.dur.map(|d| d * 1.4);
		}
		let pause = match delim {
			'.' | '!' | '?' => 0.35,
			'\0' => 0.3,
			_ => 0.18,
		};
		let intonation = if delim == '?' { Intonation::Question } else { Intonation::Statement };
		phrases.push(Phrase { segments: segs, intonation, pause, words: said });
	};
	let chars: Vec<char> = text.chars().collect();
	for (i, &c) in chars.iter().enumerate() {
		if is_letter(c) || (is_mark(c) && !cur.is_empty()) || (c == '-' && !cur.is_empty() && chars.get(i + 1).is_some_and(|n| is_letter(*n))) {
			if !digits.is_empty() {
				flush_word(&mut cur, &mut digits, &mut words);
			}
			cur.push(c);
		} else if c.is_ascii_digit() {
			if !cur.is_empty() {
				flush_word(&mut cur, &mut digits, &mut words);
			}
			digits.push(c);
		} else {
			flush_word(&mut cur, &mut digits, &mut words);
			// anything else (spaces, symbols) separates words
			if is_phrase_punct(c) {
				flush_phrase(c, &mut words);
			}
		}
	}
	flush_word(&mut cur, &mut digits, &mut words);
	flush_phrase('\0', &mut words);
	phrases
}
