//! Hungarian spelling → segments (`phonetics::hungarian`), through speech and through sung lyrics.
use chimera::anatomy::human::BodyMix;
use chimera::phonetics::english::EnglishG2P;
use chimera::phonetics::hungarian;
use chimera::phonetics::planner::{PlanOptions, plan_phrases, PhraseInput};
use chimera::phonetics::syllables::{Latin, lyrics_to_syllables, lyrics_to_syllables_in};

fn ipa(segs: &[chimera::phonetics::Segment]) -> String {
	segs.iter().map(|s| s.ipa.as_str()).collect::<Vec<_>>().join(" ")
}
fn said(w: &str) -> String {
	ipa(&hungarian::word(w, true))
}
fn sung(text: &str) -> Vec<String> {
	lyrics_to_syllables_in(text, &EnglishG2P::new(), Latin::Hungarian).iter().map(|s| s.text.clone()).collect()
}

#[test]
fn letters_and_digraphs_are_the_sounds() {
	assert_eq!(said("alma"), "ɒ l m ɒ");
	assert_eq!(said("szép"), "s e p");
	assert_eq!(said("csak"), "tʃ ɒ k");
	assert_eq!(said("gyöngy"), "ɟ ø n ɟ");
	assert_eq!(said("tyúk"), "c u k");
	assert_eq!(said("nyúl"), "ɲ u l");
	assert_eq!(said("zsír"), "ʒ i ɾ");
	assert_eq!(said("lyuk"), "j u k");
	assert_eq!(said("dzsungel"), "dʒ u ŋ g ɛ l");
	assert_eq!(said("tűz"), "t y z");
	assert_eq!(said("ő"), "ø");
	assert_eq!(said("taxi"), "t ɒ k s i");
}

#[test]
fn stress_is_on_the_first_syllable_and_length_is_kept() {
	let s = hungarian::word("kalapács", true);
	let vowels: Vec<_> = s.iter().filter(|x| x.stress.is_some()).collect();
	assert_eq!(vowels.iter().map(|v| v.stress.unwrap()).collect::<Vec<_>>(), [1, 0, 0]);
	// kor (age) and kór (disease) differ only in length
	let short = hungarian::word("kor", true)[1].dur.unwrap();
	let long = hungarian::word("kór", true)[1].dur.unwrap();
	assert!(long > short * 1.7, "{short} {long}");
	// typed apart, the accent still makes it long (o + U+0301, o + U+0308 + U+0301)
	assert_eq!(said("ko\u{301}r"), said("kór"));
	assert_eq!(said("szo\u{308}\u{301}lo\u{308}"), said("szőlö"));
}

#[test]
fn doubled_letters_are_long_consonants() {
	let itt = hungarian::word("itt", true);
	assert_eq!(ipa(&itt), "i t");
	assert!(itt[1].dur.is_some());
	assert_eq!(said("hosszú"), "h o s u");
	assert_eq!(said("meggy"), "m ɛ ɟ");
	assert_eq!(said("mennyi"), "m ɛ ɲ i");
	// rr is the trill, r one tap
	assert_eq!(said("forr"), "f o r");
	assert_eq!(said("for"), "f o ɾ");
}

#[test]
fn the_sound_rules_inside_a_word() {
	// voicing spreads backwards; v takes part but starts nothing, h devoices
	assert_eq!(said("népdal"), "n e b d ɒ l");
	assert_eq!(said("kalapban"), "k ɒ l ɒ b b ɒ n");
	assert_eq!(said("vasgyár"), "v ɒ ʒ ɟ a ɾ");
	assert_eq!(said("szívből"), "s i v b ø l");
	assert_eq!(said("kvarc"), "k v ɒ ɾ ts");
	assert_eq!(said("adhat"), "ɒ t h ɒ t");
	// palatal mergers and t d + s sz
	assert_eq!(said("látja"), "l a c ɒ");
	assert_eq!(said("hagyja"), "h ɒ ɟ ɒ");
	assert_eq!(said("tolja"), "t o j ɒ");
	assert_eq!(said("barátság"), "b ɒ ɾ a tʃ a g");
	assert_eq!(said("látszik"), "l a ts i k");
	// n takes the place of a following labial or velar
	assert_eq!(said("színpad"), "s i m p ɒ d");
	assert_eq!(said("munka"), "m u ŋ k ɒ");
	// a final h after a vowel is silent
	assert_eq!(said("méh"), "m e");
	assert_eq!(said("cseh"), "tʃ ɛ");
	// no final devoicing (unlike Russian)
	assert_eq!(said("kéz"), "k e z");
}

#[test]
fn sung_syllables_split_as_hungarian_hyphenates() {
	assert_eq!(sung("alma"), ["al", "ma"]);
	assert_eq!(sung("ablak"), ["ab", "lak"]);
	assert_eq!(sung("templom"), ["temp", "lom"]);
	// a digraph or a doubled letter is never cut
	assert_eq!(sung("asszony"), ["a", "sszony"]);
	// a compound's seam isn't known: its consonant links onto the next vowel, as it is sung
	assert_eq!(sung("Magyarország"), ["Ma", "gya", "ror", "szág"]);
	assert_eq!(sung("fiú"), ["fi", "ú"]);
	assert_eq!(sung("látja"), ["lát", "ja"]);
	// typed hyphens split as written
	assert_eq!(sung("bo-ci"), ["bo", "ci"]);
	// one syllable per note, the word's end marked
	let s = lyrics_to_syllables_in("Hull a pelyhes fehér hó", &EnglishG2P::new(), Latin::Hungarian);
	assert_eq!(s.iter().map(|x| x.text.as_str()).collect::<Vec<_>>(), ["Hull", "a", "pely", "hes", "fe", "hér", "hó"]);
	assert_eq!(s.iter().filter(|x| x.word_end).count(), 5);
	assert_eq!(s[2].nucleus.ipa, "ɛ");
	assert_eq!(ipa(&s[3].onset), "h");
}

#[test]
fn english_stays_the_default_for_latin_script() {
	let g2p = EnglishG2P::new();
	assert_eq!(lyrics_to_syllables("twinkle star", &g2p), lyrics_to_syllables_in("twinkle star", &g2p, Latin::English));
	// Korean and Russian are still read beside Hungarian
	let mixed = lyrics_to_syllables_in("szép 빵 дом", &g2p, Latin::Hungarian);
	assert_eq!(mixed.len(), 3);
	assert_eq!(mixed[2].nucleus.ipa, "o");
}

#[test]
fn numbers_are_said_in_words() {
	assert_eq!(hungarian::number_words(0), "nulla");
	assert_eq!(hungarian::number_words(2), "kettő");
	assert_eq!(hungarian::number_words(12), "tizenkettő");
	assert_eq!(hungarian::number_words(25), "huszonöt");
	assert_eq!(hungarian::number_words(100), "száz");
	assert_eq!(hungarian::number_words(222), "kétszázhuszonkettő");
	assert_eq!(hungarian::number_words(2026), "kétezer huszonhat");
	assert_eq!(hungarian::number_words(1956), "ezer kilencszázötvenhat");
}

#[test]
fn speech_phrases_plan_and_sound() {
	let phrases = hungarian::to_phrases("Jó napot kívánok! Hallasz engem? 3 alma.");
	assert_eq!(phrases.len(), 3);
	assert_eq!(phrases[0].words, ["Jó", "napot", "kívánok"]);
	assert_eq!(phrases[2].words, ["három", "alma"]);
	assert_eq!(format!("{:?}", phrases[1].intonation), "Question");
	let input: Vec<PhraseInput> = phrases.iter().map(|p| PhraseInput { segments: p.segments.clone(), intonation: Some(p.intonation), pause: Some(p.pause) }).collect();
	let plan = plan_phrases(&input, &PlanOptions { body: BodyMix::FEMALE, t0: 0.0, ..Default::default() });
	assert!(plan.end > 2.0 && plan.end < 6.0, "{}", plan.end);
	assert!(!plan.gestures.is_empty());
	// every sound the front end writes is one the planner knows
	assert!(plan.segments.iter().all(|s| s.kind != "?"), "{:?}", plan.segments.iter().find(|s| s.kind == "?"));
}
