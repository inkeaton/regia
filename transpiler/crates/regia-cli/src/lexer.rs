//! The Regia 1.5 lexer.
//!
//! `scan` splits source text into raw tokens, knowing nothing about lines.
//! `layout`, still to come, will turn them into the tokens the parser reads
//! (spec chapter 23, *What the lexer hands to the parser*).

/// What a token is.
///
/// Every reserved word has a kind of its own, in the order and families of
/// spec chapter 01, *Reserved words*.
#[derive(Debug, PartialEq)]
enum SyntaxKind {
    // == Text, names and errors ===============================================
    /// A run of spaces and tabs, one token however long.
    Whitespace,
    /// A line break, `\n` or `\r\n`.
    LineBreak,
    /// A character no other kind takes, one character per token.
    Error,
    /// The UTF-8 byte order mark `\u{FEFF}`, at offset 0 only.
    ByteOrderMark,
    /// A name that isn't a reserved word (chapter 01).
    Name,

    // == Structure ============================================================
    /// `IMPORT`, a structure word (chapter 10).
    ImportKw,
    /// `AS`, a structure word (chapter 10).
    AsKw,
    /// `PLAYBOOK`, a structure word (chapter 15).
    PlaybookKw,
    /// `PLOT`, a structure word (chapter 15).
    PlotKw,
    /// `ROLE`, a structure word (chapter 15).
    RoleKw,
    /// `CAST`, a structure word (chapter 15).
    CastKw,
    /// `PHASE`, a structure word (chapters 16 and 20).
    PhaseKw,
    /// `INITIAL`, a structure word (chapters 16 and 20).
    InitialKw,
    /// `DURING`, a structure word (chapters 16 and 20).
    DuringKw,
    /// `PRECEDENCE`, a structure word (chapter 13).
    PrecedenceKw,
    /// `OVER`, a structure word (chapter 13).
    OverKw,
    /// `ON`, a structure word (chapter 13).
    OnKw,
    /// `SELF`, a structure word (chapter 13).
    SelfKw,
    /// `PARENT`, a structure word, written in `EXITED, BY PARENT` (chapter
    /// 20) and retired in `PRECEDENCE` (chapter 13).
    ParentKw,

    // == Vocabulary ===========================================================
    /// `FACT`, a Vocabulary word (chapter 05).
    FactKw,
    /// `CUE`, a Vocabulary word (chapter 05).
    CueKw,
    /// `GOAL`, a Vocabulary word (chapter 05).
    GoalKw,
    /// `ACTION`, a Vocabulary word (chapter 05).
    ActionKw,
    /// `NAME`, a Vocabulary word (chapter 03).
    NameKw,
    /// `GAME`, a Vocabulary word (chapter 10).
    GameKw,
    /// `TRAIT`, a Vocabulary word (chapter 14).
    TraitKw,
    /// `MOOD`, a Vocabulary word (chapter 14).
    MoodKw,

    // == Plan headers =========================================================
    /// `WHEN`, a Plan header (chapter 05).
    WhenKw,
    /// `TO`, a Plan header (chapter 05).
    ToKw,
    /// `AFTER`, a Plan header (chapter 12).
    AfterKw,
    /// `GIVEN`, a Plan header (chapter 06).
    GivenKw,
    /// `ELSE`, a Plan header (chapter 06).
    ElseKw,

    // == Trigger kind words ===================================================
    /// `RECORDED`, a Trigger kind word (chapters 05 and 11).
    RecordedKw,
    /// `FORGOTTEN`, a Trigger kind word (chapters 05 and 11).
    ForgottenKw,
    /// `REACHED`, a Trigger kind word (chapters 05 and 11).
    ReachedKw,
    /// `DROPPED`, a Trigger kind word (chapters 05 and 11).
    DroppedKw,
    /// `FAILED`, a Trigger kind word (chapters 05 and 11).
    FailedKw,
    /// `ENDED`, a Trigger kind word (chapters 05 and 11).
    EndedKw,
    /// `FINISHED`, a Trigger kind word (chapter 17).
    FinishedKw,
    /// `ENTERED`, a Trigger kind word (chapter 20).
    EnteredKw,
    /// `EXITED`, a Trigger kind word (chapter 20).
    ExitedKw,
    /// `ASSIGNED`, a Trigger kind word (chapter 15).
    AssignedKw,
    /// `REMOVED`, a Trigger kind word (chapter 15).
    RemovedKw,
    /// `JOINED`, a Trigger kind word (chapter 19).
    JoinedKw,
    /// `LEFT`, a Trigger kind word (chapter 19).
    LeftKw,
    /// `EMPTIED`, a Trigger kind word (chapter 19).
    EmptiedKw,
    /// `TOLD`, a Trigger kind word reserved for later (chapter 07).
    ToldKw,
    /// `AGREED`, a Trigger kind word reserved for later (chapter 07).
    AgreedKw,
    /// `REFUSED`, a Trigger kind word reserved for later (chapter 07).
    RefusedKw,

    // == Clauses and complements ==============================================
    /// `FROM`, a clause word (chapter 05).
    FromKw,
    /// `BY`, a clause word (chapter 05).
    ByKw,
    /// `WITH`, a clause word (chapters 11 and 17).
    WithKw,
    /// `WITHOUT`, a clause word (chapter 08).
    WithoutKw,
    /// `WAITING`, a clause word (chapter 08).
    WaitingKw,
    /// `UNTIL`, a clause word (chapter 12).
    UntilKw,
    /// `SUITS`, a clause word (chapter 14).
    SuitsKw,
    /// `AT`, a clause word (chapter 14).
    AtKw,
    /// `ABOVE`, a clause word (chapter 14).
    AboveKw,
    /// `BELOW`, a clause word (chapter 14).
    BelowKw,
    /// `WEIGHT`, a clause word (chapters 09 and 26).
    WeightKw,
    /// `HIGHEST`, a clause word (chapter 26).
    HighestKw,
    /// `LOWEST`, a clause word (chapter 26).
    LowestKw,
    /// `MAPPING`, a clause word (chapter 15).
    MappingKw,
    /// `EXCEPT`, a clause word (chapter 15).
    ExceptKw,
    /// `OF`, a clause word (chapter 15).
    OfKw,
    /// `ALL`, a clause word (chapter 18).
    AllKw,

    // == Values and units =====================================================
    /// `ME`, a value word (chapter 03).
    MeKw,
    /// `DIRECTOR`, a value word (chapter 05).
    DirectorKw,
    /// `EVERYONE`, a value word (chapter 07).
    EveryoneKw,
    /// `SECOND`, a time unit (chapter 12).
    SecondKw,
    /// `SECONDS`, a time unit (chapter 12).
    SecondsKw,
    /// `MINUTE`, a time unit (chapter 12).
    MinuteKw,
    /// `MINUTES`, a time unit (chapter 12).
    MinutesKw,
    /// `RANDOM`, a value word (chapter 04).
    RandomKw,
    /// `COUNT`, a value word (chapter 26).
    CountKw,

    // == Conditions ===========================================================
    /// `NOT`, a condition word (chapter 06).
    NotKw,
    /// `AND`, a condition word (chapter 06).
    AndKw,
    /// `OR`, a condition word (chapter 06).
    OrKw,
    /// `PURSUING`, a condition word (chapter 06).
    PursuingKw,
    /// `IN`, a condition word (chapter 20).
    InKw,
    /// `RUNNING`, a condition word (chapter 17).
    RunningKw,
    /// `PLAYS`, a condition word (chapter 15).
    PlaysKw,
    /// `SENT`, a condition word (chapter 18).
    SentKw,

    // == Agent Statements =====================================================
    /// `DO`, an Agent Statement (chapter 08).
    DoKw,
    /// `RECORD`, an Agent Statement (chapter 08).
    RecordKw,
    /// `FORGET`, an Agent Statement (chapter 08).
    ForgetKw,
    /// `UPDATE`, an Agent Statement (chapter 08).
    UpdateKw,
    /// `PURSUE`, an Agent Statement (chapter 08).
    PursueKw,
    /// `DROP`, an Agent Statement (chapter 08).
    DropKw,
    /// `PRINT`, an Agent Statement (chapter 08).
    PrintKw,
    /// `WAIT`, an Agent Statement (chapter 08).
    WaitKw,
    /// `TELL`, an Agent Statement (chapter 07).
    TellKw,
    /// `ASK`, an Agent Statement (chapter 07).
    AskKw,
    /// `SIGNAL`, an Agent Statement (chapter 07).
    SignalKw,
    /// `FAIL`, an Agent Statement (chapter 11).
    FailKw,
    /// `SHIFT`, an Agent Statement (chapter 14).
    ShiftKw,
    /// `LET`, an Agent Statement (chapter 04).
    LetKw,
    /// `BE`, an Agent Statement (chapter 04).
    BeKw,
    /// `PASS`, an Agent Statement (chapter 01).
    PassKw,
    /// `REFUSE`, an Agent Statement reserved for later (chapter 07).
    RefuseKw,

    // == Control flow =========================================================
    /// `IF`, a control flow word (chapter 06).
    IfKw,
    /// `RANDOMLY`, a control flow word (chapter 09).
    RandomlyKw,
    /// `OPTION`, a control flow word (chapter 09).
    OptionKw,
    /// `FOR`, a control flow word (chapter 26).
    ForKw,
    /// `EACH`, a control flow word (chapter 26).
    EachKw,

    // == Director Statements ==================================================
    /// `ASSIGN`, a Director Statement (chapter 15).
    AssignKw,
    /// `REMOVE`, a Director Statement (chapter 15).
    RemoveKw,
    /// `START`, a Director Statement (chapter 17).
    StartKw,
    /// `SUBPLOT`, a Director Statement (chapter 17).
    SubplotKw,
    /// `END`, a Director Statement (chapter 17).
    EndKw,
    /// `ENTER`, a Director Statement (chapter 20).
    EnterKw,

    // == Instancing ===========================================================
    /// `ROOT`, an Instancing word (chapter 21).
    RootKw,
    /// `KIND`, an Instancing word (chapter 21).
    KindKw,
    /// `AGENT`, an Instancing word (chapter 21).
    AgentKw,
    /// `LIKE`, an Instancing word (chapter 21).
    LikeKw,
    /// `NO`, an Instancing word (chapter 21).
    NoKw,
    /// `SEED`, an Instancing word (chapter 21).
    SeedKw,
    /// `TARGET`, an Instancing word (chapter 21).
    TargetKw,

    // == Retired keywords =====================================================
    /// `EVENT`, retired for `CUE` (chapter 05).
    EventKw,
    /// `LEARNED`, retired for `RECORDED` (chapter 05).
    LearnedKw,
    /// `CHANGE`, retired for `UPDATE` (chapter 08).
    ChangeKw,
    /// `LEARN`, retired for `RECORD` (chapter 08).
    LearnKw,
    /// `EITHER`, retired for `RANDOMLY` (chapter 09).
    EitherKw,
    /// `UNASSIGN`, retired for `REMOVE` (chapter 15).
    UnassignKw,
    /// `UNASSIGNED`, retired for `REMOVED` (chapter 15).
    UnassignedKw,
    /// `PERCENT`, retired for `%` (chapter 15).
    PercentKw,
    /// `SHIFTS`, retired for `SHIFT` as a Plan's first Statement (chapter 14).
    ShiftsKw,
    /// `TIES`, retired: delete it, or write `OVER` (chapter 13).
    TiesKw,
    /// `STARTS`, retired with `STARTS WITH` (chapter 16).
    StartsKw,
    /// `OUTCOME`, retired with `ENDED WITHOUT OUTCOME` (chapter 17).
    OutcomeKw,
    /// `TRANSITION`, retired for `ENTER` (chapter 20).
    TransitionKw,
}

/// A token: its kind, and the bytes of the source it covers.
#[derive(Debug, PartialEq)]
struct Token {
    /// What the token is.
    kind: SyntaxKind,
    /// The bytes of the source the token covers.
    range: std::ops::Range<usize>,
}

/// A Diagnostic's code: which check reported it.
///
/// One variant per code. The codes are listed in each spec chapter's
/// *Transpiler checks*, and named as chapter 27 spells them.
#[derive(Debug, PartialEq)]
enum Code {
    /// A character Regia doesn't use outside a String or a comment
    /// (chapter 01).
    R01_12StrayCharacter,
}

/// An error or a warning, and the bytes of the source it points at.
#[derive(Debug, PartialEq)]
struct Diagnostic {
    /// Which check reported it.
    code: Code,
    /// The bytes of the source it points at.
    range: std::ops::Range<usize>,
}

/// What `scan` returns: the tokens, and the Diagnostics beside them.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "only tests read `Lexed`'s fields until M2")
)]
struct Lexed {
    /// Every token, in source order.
    tokens: Vec<Token>,
    /// What `scan` reported, in source order.
    diagnostics: Vec<Diagnostic>,
}

/// Splits `text` into tokens, in order.
///
/// Every byte of `text` is in exactly one token, so joining the tokens'
/// text gives back `text`.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "only tests call `scan` until M2's `regia build`")
)]
fn scan(text: &str) -> Lexed {
    let mut diagnostics: Vec<Diagnostic> = Vec::new();
    let mut tokens: Vec<Token> = Vec::new();
    let mut pos = 0;

    loop {
        let rest = &text[pos..];
        let token_length = name_length(rest);

        let (kind, length) = if rest.starts_with("\u{FEFF}") && pos == 0 {
            (SyntaxKind::ByteOrderMark, '\u{FEFF}'.len_utf8())
        } else if rest.starts_with("\r\n") {
            (SyntaxKind::LineBreak, 2)
        } else if rest.starts_with("\n") {
            (SyntaxKind::LineBreak, 1)
        } else if rest.starts_with([' ', '\t']) {
            let trimmed = rest.trim_start_matches([' ', '\t']);
            // `trimmed` is a suffix of `rest`, so it's never longer
            (SyntaxKind::Whitespace, rest.len() - trimmed.len())
        } else if token_length > 0 {
            (word_kind(&rest[..token_length]), token_length)
        } else {
            match rest.chars().next() {
                Some(character) => {
                    let error_length = character.len_utf8();
                    diagnostics.push(Diagnostic {
                        code: Code::R01_12StrayCharacter,
                        range: pos..pos + error_length,
                    });
                    (SyntaxKind::Error, error_length)
                }
                None => break,
            }
        };

        tokens.push(Token {
            kind,
            range: pos..pos + length,
        });

        pos += length;
    }

    Lexed {
        tokens,
        diagnostics,
    }
}

/// Returns `tokens` as text, one line per token: kind, range and text.
///
/// A line reads `WhenKw@0..4 "WHEN"`, like a token in rowan's tree dump. The
/// text is escaped, so a line break's `"\n"` stays on its line. `text` is the
/// source `tokens` were scanned from (spec chapter 23, *Tests*).
#[cfg_attr(not(test), expect(dead_code, reason = "only tests call `token_dump`"))]
fn token_dump(text: &str, tokens: &[Token]) -> String {
    let mut dump = String::new();
    for token in tokens {
        dump.push_str(&format!(
            "{:?}@{:?} {:?}\n",
            token.kind,
            token.range,
            &text[token.range.clone()]
        ));
    }
    dump
}

/// Returns the length in bytes of the name at the start of `rest`.
///
/// A name is an ASCII letter, then ASCII letters, digits or `_` (spec
/// chapter 01, *Names, Strings and characters*).
///
/// # Returns
///
/// The name's length, or 0 when `rest` doesn't start with an ASCII letter.
fn name_length(rest: &str) -> usize {
    match rest.chars().next() {
        None => return 0,
        Some(first) => {
            if !first.is_ascii_alphabetic() {
                return 0;
            }
        }
    }

    for (i, character) in rest.char_indices() {
        if !(character.is_ascii_alphanumeric() || character == '_') {
            return i;
        }
    }

    rest.len()
}

/// Returns the kind of `word`.
///
/// A reserved word has its own kind only when spelled exactly, in capitals:
/// `WHEN` is [`SyntaxKind::WhenKw`], `when` is [`SyntaxKind::Name`]. Any other
/// word is [`SyntaxKind::Name`].
fn word_kind(word: &str) -> SyntaxKind {
    match word {
        "IMPORT" => SyntaxKind::ImportKw,
        "AS" => SyntaxKind::AsKw,
        "PLAYBOOK" => SyntaxKind::PlaybookKw,
        "PLOT" => SyntaxKind::PlotKw,
        "ROLE" => SyntaxKind::RoleKw,
        "CAST" => SyntaxKind::CastKw,
        "PHASE" => SyntaxKind::PhaseKw,
        "INITIAL" => SyntaxKind::InitialKw,
        "DURING" => SyntaxKind::DuringKw,
        "PRECEDENCE" => SyntaxKind::PrecedenceKw,
        "OVER" => SyntaxKind::OverKw,
        "ON" => SyntaxKind::OnKw,
        "SELF" => SyntaxKind::SelfKw,
        "PARENT" => SyntaxKind::ParentKw,
        "FACT" => SyntaxKind::FactKw,
        "CUE" => SyntaxKind::CueKw,
        "GOAL" => SyntaxKind::GoalKw,
        "ACTION" => SyntaxKind::ActionKw,
        "NAME" => SyntaxKind::NameKw,
        "GAME" => SyntaxKind::GameKw,
        "TRAIT" => SyntaxKind::TraitKw,
        "MOOD" => SyntaxKind::MoodKw,
        "WHEN" => SyntaxKind::WhenKw,
        "TO" => SyntaxKind::ToKw,
        "AFTER" => SyntaxKind::AfterKw,
        "GIVEN" => SyntaxKind::GivenKw,
        "ELSE" => SyntaxKind::ElseKw,
        "RECORDED" => SyntaxKind::RecordedKw,
        "FORGOTTEN" => SyntaxKind::ForgottenKw,
        "REACHED" => SyntaxKind::ReachedKw,
        "DROPPED" => SyntaxKind::DroppedKw,
        "FAILED" => SyntaxKind::FailedKw,
        "ENDED" => SyntaxKind::EndedKw,
        "FINISHED" => SyntaxKind::FinishedKw,
        "ENTERED" => SyntaxKind::EnteredKw,
        "EXITED" => SyntaxKind::ExitedKw,
        "ASSIGNED" => SyntaxKind::AssignedKw,
        "REMOVED" => SyntaxKind::RemovedKw,
        "JOINED" => SyntaxKind::JoinedKw,
        "LEFT" => SyntaxKind::LeftKw,
        "EMPTIED" => SyntaxKind::EmptiedKw,
        "TOLD" => SyntaxKind::ToldKw,
        "AGREED" => SyntaxKind::AgreedKw,
        "REFUSED" => SyntaxKind::RefusedKw,
        "FROM" => SyntaxKind::FromKw,
        "BY" => SyntaxKind::ByKw,
        "WITH" => SyntaxKind::WithKw,
        "WITHOUT" => SyntaxKind::WithoutKw,
        "WAITING" => SyntaxKind::WaitingKw,
        "UNTIL" => SyntaxKind::UntilKw,
        "SUITS" => SyntaxKind::SuitsKw,
        "AT" => SyntaxKind::AtKw,
        "ABOVE" => SyntaxKind::AboveKw,
        "BELOW" => SyntaxKind::BelowKw,
        "WEIGHT" => SyntaxKind::WeightKw,
        "HIGHEST" => SyntaxKind::HighestKw,
        "LOWEST" => SyntaxKind::LowestKw,
        "MAPPING" => SyntaxKind::MappingKw,
        "EXCEPT" => SyntaxKind::ExceptKw,
        "OF" => SyntaxKind::OfKw,
        "ALL" => SyntaxKind::AllKw,
        "ME" => SyntaxKind::MeKw,
        "DIRECTOR" => SyntaxKind::DirectorKw,
        "EVERYONE" => SyntaxKind::EveryoneKw,
        "SECOND" => SyntaxKind::SecondKw,
        "SECONDS" => SyntaxKind::SecondsKw,
        "MINUTE" => SyntaxKind::MinuteKw,
        "MINUTES" => SyntaxKind::MinutesKw,
        "RANDOM" => SyntaxKind::RandomKw,
        "COUNT" => SyntaxKind::CountKw,
        "NOT" => SyntaxKind::NotKw,
        "AND" => SyntaxKind::AndKw,
        "OR" => SyntaxKind::OrKw,
        "PURSUING" => SyntaxKind::PursuingKw,
        "IN" => SyntaxKind::InKw,
        "RUNNING" => SyntaxKind::RunningKw,
        "PLAYS" => SyntaxKind::PlaysKw,
        "SENT" => SyntaxKind::SentKw,
        "DO" => SyntaxKind::DoKw,
        "RECORD" => SyntaxKind::RecordKw,
        "FORGET" => SyntaxKind::ForgetKw,
        "UPDATE" => SyntaxKind::UpdateKw,
        "PURSUE" => SyntaxKind::PursueKw,
        "DROP" => SyntaxKind::DropKw,
        "PRINT" => SyntaxKind::PrintKw,
        "WAIT" => SyntaxKind::WaitKw,
        "TELL" => SyntaxKind::TellKw,
        "ASK" => SyntaxKind::AskKw,
        "SIGNAL" => SyntaxKind::SignalKw,
        "FAIL" => SyntaxKind::FailKw,
        "SHIFT" => SyntaxKind::ShiftKw,
        "LET" => SyntaxKind::LetKw,
        "BE" => SyntaxKind::BeKw,
        "PASS" => SyntaxKind::PassKw,
        "REFUSE" => SyntaxKind::RefuseKw,
        "IF" => SyntaxKind::IfKw,
        "RANDOMLY" => SyntaxKind::RandomlyKw,
        "OPTION" => SyntaxKind::OptionKw,
        "FOR" => SyntaxKind::ForKw,
        "EACH" => SyntaxKind::EachKw,
        "ASSIGN" => SyntaxKind::AssignKw,
        "REMOVE" => SyntaxKind::RemoveKw,
        "START" => SyntaxKind::StartKw,
        "SUBPLOT" => SyntaxKind::SubplotKw,
        "END" => SyntaxKind::EndKw,
        "ENTER" => SyntaxKind::EnterKw,
        "ROOT" => SyntaxKind::RootKw,
        "KIND" => SyntaxKind::KindKw,
        "AGENT" => SyntaxKind::AgentKw,
        "LIKE" => SyntaxKind::LikeKw,
        "NO" => SyntaxKind::NoKw,
        "SEED" => SyntaxKind::SeedKw,
        "TARGET" => SyntaxKind::TargetKw,
        "EVENT" => SyntaxKind::EventKw,
        "LEARNED" => SyntaxKind::LearnedKw,
        "CHANGE" => SyntaxKind::ChangeKw,
        "LEARN" => SyntaxKind::LearnKw,
        "EITHER" => SyntaxKind::EitherKw,
        "UNASSIGN" => SyntaxKind::UnassignKw,
        "UNASSIGNED" => SyntaxKind::UnassignedKw,
        "PERCENT" => SyntaxKind::PercentKw,
        "SHIFTS" => SyntaxKind::ShiftsKw,
        "TIES" => SyntaxKind::TiesKw,
        "STARTS" => SyntaxKind::StartsKw,
        "OUTCOME" => SyntaxKind::OutcomeKw,
        "TRANSITION" => SyntaxKind::TransitionKw,
        _ => SyntaxKind::Name,
    }
}

// == Tests ====================================================================

#[cfg(test)]
#[allow(clippy::missing_panics_doc, reason = "a panic is how a test fails")]
mod tests {
    use super::*;
    use insta::assert_snapshot;

    // == Whitespace, line breaks and the byte order mark ======================

    /// A space between two names is one whitespace token.
    #[test]
    fn space_is_whitespace() {
        let tokens = scan("a b").tokens;
        assert_eq!(
            tokens,
            vec![
                Token {
                    kind: SyntaxKind::Name,
                    range: 0..1
                },
                Token {
                    kind: SyntaxKind::Whitespace,
                    range: 1..2
                },
                Token {
                    kind: SyntaxKind::Name,
                    range: 2..3
                },
            ]
        );
    }

    /// `\r\n` is one line break token.
    #[test]
    fn rn_is_one_linebreak() {
        let tokens = scan("a\r\nb").tokens;
        assert_eq!(
            tokens,
            vec![
                Token {
                    kind: SyntaxKind::Name,
                    range: 0..1
                },
                Token {
                    kind: SyntaxKind::LineBreak,
                    range: 1..3
                },
                Token {
                    kind: SyntaxKind::Name,
                    range: 3..4
                },
            ]
        );
    }

    /// A name, a space and `\r\n` are three tokens with their own ranges.
    #[test]
    fn using_all_three_kinds_together() {
        let tokens = scan("a \r\n").tokens;
        assert_eq!(
            tokens,
            vec![
                Token {
                    kind: SyntaxKind::Name,
                    range: 0..1
                },
                Token {
                    kind: SyntaxKind::Whitespace,
                    range: 1..2
                },
                Token {
                    kind: SyntaxKind::LineBreak,
                    range: 2..4
                },
            ]
        );
    }

    /// A byte order mark at offset 0 is a token of its own kind.
    #[test]
    fn bom_at_the_start_is_ok() {
        let tokens = scan("\u{FEFF}a").tokens;
        assert_eq!(
            tokens,
            vec![
                Token {
                    kind: SyntaxKind::ByteOrderMark,
                    range: 0..3
                },
                Token {
                    kind: SyntaxKind::Name,
                    range: 3..4
                },
            ]
        );
    }

    /// A byte order mark after offset 0 is an `Error` token, reported as
    /// `R01_12-stray-character`.
    #[test]
    fn bom_not_at_the_start_is_an_error() {
        let lexed = scan("a\u{FEFF}");
        assert_eq!(
            lexed.tokens,
            vec![
                Token {
                    kind: SyntaxKind::Name,
                    range: 0..1
                },
                Token {
                    kind: SyntaxKind::Error,
                    range: 1..4
                },
            ]
        );
        assert_eq!(
            lexed.diagnostics,
            vec![Diagnostic {
                code: Code::R01_12StrayCharacter,
                range: 1..4
            }]
        );
    }

    /// A `\r` without `\n` is an `Error` token, reported as
    /// `R01_12-stray-character`.
    #[test]
    fn alone_r_is_an_error() {
        let lexed = scan("a\rb");
        assert_eq!(
            lexed.tokens,
            vec![
                Token {
                    kind: SyntaxKind::Name,
                    range: 0..1
                },
                Token {
                    kind: SyntaxKind::Error,
                    range: 1..2
                },
                Token {
                    kind: SyntaxKind::Name,
                    range: 2..3
                },
            ]
        );
        assert_eq!(
            lexed.diagnostics,
            vec![Diagnostic {
                code: Code::R01_12StrayCharacter,
                range: 1..2
            }]
        );
    }

    /// A run of spaces and tabs is one whitespace token.
    #[test]
    fn multiple_whitespace_is_one_token() {
        let tokens = scan("  \t\n").tokens;
        assert_eq!(
            tokens,
            vec![
                Token {
                    kind: SyntaxKind::Whitespace,
                    range: 0..3
                },
                Token {
                    kind: SyntaxKind::LineBreak,
                    range: 3..4
                },
            ]
        );
    }

    /// `è`, two bytes long, is one `Error` token.
    #[test]
    fn utf_is_a_single_token() {
        let tokens = scan("ab cè\n").tokens;
        assert_eq!(
            tokens,
            vec![
                Token {
                    kind: SyntaxKind::Name,
                    range: 0..2
                },
                Token {
                    kind: SyntaxKind::Whitespace,
                    range: 2..3
                },
                Token {
                    kind: SyntaxKind::Name,
                    range: 3..4
                },
                Token {
                    kind: SyntaxKind::Error,
                    range: 4..6
                },
                Token {
                    kind: SyntaxKind::LineBreak,
                    range: 6..7
                },
            ]
        );
    }

    /// Joining the text of every token gives back the input.
    #[test]
    fn joined_tokens_are_the_input() {
        let text = "a b\r\nce f\n";
        let tokens = scan(text).tokens;
        let mut stitched: String = String::new();
        for tok in &tokens {
            stitched.push_str(&text[tok.range.clone()]);
        }
        assert_eq!(text, stitched);
    }

    // == Names and reserved words =============================================

    /// `scan` gives a keyword its own kind and any other word `Name`, and
    /// reports nothing.
    #[test]
    fn scan_keywords_and_names() {
        let lexed = scan("WHEN food_served");
        assert_eq!(
            lexed.tokens,
            vec![
                Token {
                    kind: SyntaxKind::WhenKw,
                    range: 0..4
                },
                Token {
                    kind: SyntaxKind::Whitespace,
                    range: 4..5
                },
                Token {
                    kind: SyntaxKind::Name,
                    range: 5..16
                },
            ]
        );
        assert_eq!(lexed.diagnostics, vec![]);
    }

    /// A keyword matches only when spelled exactly; other words are names.
    #[test]
    fn recognise_keywords_and_names() {
        assert_eq!(word_kind("WHEN"), SyntaxKind::WhenKw);
        assert_eq!(word_kind("TO"), SyntaxKind::ToKw);
        assert_eq!(word_kind("AFTER"), SyntaxKind::AfterKw);
        assert_eq!(word_kind("GIVEN"), SyntaxKind::GivenKw);
        assert_eq!(word_kind("ELSE"), SyntaxKind::ElseKw);
        assert_eq!(word_kind("given"), SyntaxKind::Name);
        assert_eq!(word_kind("when"), SyntaxKind::Name);
        assert_eq!(word_kind("BELIEVE"), SyntaxKind::Name);
        assert_eq!(word_kind("food_served"), SyntaxKind::Name);
    }

    /// The words added by the syntax amendments of 2026-12-03 have kinds.
    #[test]
    fn amended_words_are_keywords() {
        assert_eq!(word_kind("RECORD"), SyntaxKind::RecordKw);
        assert_eq!(word_kind("RECORDED"), SyntaxKind::RecordedKw);
        assert_eq!(word_kind("ABOVE"), SyntaxKind::AboveKw);
        assert_eq!(word_kind("BELOW"), SyntaxKind::BelowKw);
    }

    /// The words those amendments retired stay reserved, so they aren't names.
    #[test]
    fn newly_retired_words_are_keywords() {
        assert_eq!(word_kind("LEARN"), SyntaxKind::LearnKw);
        assert_eq!(word_kind("LEARNED"), SyntaxKind::LearnedKw);
        assert_eq!(word_kind("SHIFTS"), SyntaxKind::ShiftsKw);
        assert_eq!(word_kind("TIES"), SyntaxKind::TiesKw);
    }

    /// Every reserved word has a kind of its own, and none is `Name`.
    #[test]
    fn assign_one_kind_per_keyword() {
        let keywords: [&str; 126] = [
            "IMPORT",
            "AS",
            "PLAYBOOK",
            "PLOT",
            "ROLE",
            "CAST",
            "PHASE",
            "INITIAL",
            "DURING",
            "PRECEDENCE",
            "OVER",
            "ON",
            "SELF",
            "PARENT",
            "FACT",
            "CUE",
            "GOAL",
            "ACTION",
            "NAME",
            "GAME",
            "TRAIT",
            "MOOD",
            "WHEN",
            "TO",
            "AFTER",
            "GIVEN",
            "ELSE",
            "RECORDED",
            "FORGOTTEN",
            "REACHED",
            "DROPPED",
            "FAILED",
            "ENDED",
            "FINISHED",
            "ENTERED",
            "EXITED",
            "ASSIGNED",
            "REMOVED",
            "JOINED",
            "LEFT",
            "EMPTIED",
            "TOLD",
            "AGREED",
            "REFUSED",
            "FROM",
            "BY",
            "WITH",
            "WITHOUT",
            "WAITING",
            "UNTIL",
            "SUITS",
            "AT",
            "ABOVE",
            "BELOW",
            "WEIGHT",
            "HIGHEST",
            "LOWEST",
            "MAPPING",
            "EXCEPT",
            "OF",
            "ALL",
            "ME",
            "DIRECTOR",
            "EVERYONE",
            "SECOND",
            "SECONDS",
            "MINUTE",
            "MINUTES",
            "RANDOM",
            "COUNT",
            "NOT",
            "AND",
            "OR",
            "PURSUING",
            "IN",
            "RUNNING",
            "PLAYS",
            "SENT",
            "DO",
            "RECORD",
            "FORGET",
            "UPDATE",
            "PURSUE",
            "DROP",
            "PRINT",
            "WAIT",
            "TELL",
            "ASK",
            "SIGNAL",
            "FAIL",
            "SHIFT",
            "LET",
            "BE",
            "PASS",
            "REFUSE",
            "IF",
            "RANDOMLY",
            "OPTION",
            "FOR",
            "EACH",
            "ASSIGN",
            "REMOVE",
            "START",
            "SUBPLOT",
            "END",
            "ENTER",
            "ROOT",
            "KIND",
            "AGENT",
            "LIKE",
            "NO",
            "SEED",
            "TARGET",
            "EVENT",
            "LEARNED",
            "CHANGE",
            "LEARN",
            "EITHER",
            "UNASSIGN",
            "UNASSIGNED",
            "PERCENT",
            "SHIFTS",
            "TIES",
            "STARTS",
            "OUTCOME",
            "TRANSITION",
        ];
        for first in keywords {
            let mut same = 0;
            for second in keywords {
                if word_kind(first) == word_kind(second) {
                    same += 1;
                }
            }
            assert_ne!(word_kind(first), SyntaxKind::Name);
            assert_eq!(same, 1, "{first:?} shares its kind");
        }
    }

    /// `WHENEVER` is one name, not `WHEN` followed by more.
    #[test]
    fn whenever_is_not_a_keyword() {
        let tokens = scan("WHENEVER true").tokens;
        assert_eq!(
            tokens,
            vec![
                Token {
                    kind: SyntaxKind::Name,
                    range: 0..8
                },
                Token {
                    kind: SyntaxKind::Whitespace,
                    range: 8..9
                },
                Token {
                    kind: SyntaxKind::Name,
                    range: 9..13
                },
            ]
        );
    }

    /// `ROOT`, an Instancing word, is a keyword in any file.
    #[test]
    fn root_is_a_keyword() {
        let tokens = scan("ROOT true").tokens;
        assert_eq!(
            tokens,
            vec![
                Token {
                    kind: SyntaxKind::RootKw,
                    range: 0..4
                },
                Token {
                    kind: SyntaxKind::Whitespace,
                    range: 4..5
                },
                Token {
                    kind: SyntaxKind::Name,
                    range: 5..9
                },
            ]
        );
    }

    /// A retired keyword, `EVENT`, still has a kind of its own.
    #[test]
    fn event_is_a_keyword() {
        let tokens = scan("a EVENT\n").tokens;
        assert_eq!(
            tokens,
            vec![
                Token {
                    kind: SyntaxKind::Name,
                    range: 0..1
                },
                Token {
                    kind: SyntaxKind::Whitespace,
                    range: 1..2
                },
                Token {
                    kind: SyntaxKind::EventKw,
                    range: 2..7
                },
                Token {
                    kind: SyntaxKind::LineBreak,
                    range: 7..8
                },
            ]
        );
    }

    /// A keyword reserved for later, `TOLD`, already has a kind of its own.
    #[test]
    fn told_is_a_keyword() {
        let tokens = scan("b TOLD\n").tokens;
        assert_eq!(
            tokens,
            vec![
                Token {
                    kind: SyntaxKind::Name,
                    range: 0..1
                },
                Token {
                    kind: SyntaxKind::Whitespace,
                    range: 1..2
                },
                Token {
                    kind: SyntaxKind::ToldKw,
                    range: 2..6
                },
                Token {
                    kind: SyntaxKind::LineBreak,
                    range: 6..7
                },
            ]
        );
    }

    /// A `_` can't start a name: it is an `Error`, and the name follows it.
    #[test]
    fn underscore_is_not_allowed_at_the_start() {
        let tokens = scan("_hi WHEN").tokens;
        assert_eq!(
            tokens,
            vec![
                Token {
                    kind: SyntaxKind::Error,
                    range: 0..1
                },
                Token {
                    kind: SyntaxKind::Name,
                    range: 1..3
                },
                Token {
                    kind: SyntaxKind::Whitespace,
                    range: 3..4
                },
                Token {
                    kind: SyntaxKind::WhenKw,
                    range: 4..8
                },
            ]
        );
    }

    /// A name stops at a non-ASCII character, which is an `Error`.
    #[test]
    fn utf8_is_not_allowed_in_names() {
        let tokens = scan("caffè").tokens;
        assert_eq!(
            tokens,
            vec![
                Token {
                    kind: SyntaxKind::Name,
                    range: 0..4
                },
                Token {
                    kind: SyntaxKind::Error,
                    range: 4..6
                },
            ]
        );
    }

    /// A digit can't start a name: it is an `Error`, and the name follows it.
    #[test]
    fn names_cannot_start_with_a_number() {
        let tokens = scan("2food").tokens;
        assert_eq!(
            tokens,
            vec![
                Token {
                    kind: SyntaxKind::Error,
                    range: 0..1
                },
                Token {
                    kind: SyntaxKind::Name,
                    range: 1..5
                },
            ]
        );
    }

    /// A stray `$` is one `Error` token, with one `R01_12-stray-character`
    /// at the same bytes.
    #[test]
    fn a_stray_character_is_reported_once() {
        let lexed = scan("DO $glare");
        assert_eq!(
            lexed.diagnostics,
            vec![Diagnostic {
                code: Code::R01_12StrayCharacter,
                range: 3..4
            },]
        );
        assert_eq!(
            lexed.tokens,
            vec![
                Token {
                    kind: SyntaxKind::DoKw,
                    range: 0..2
                },
                Token {
                    kind: SyntaxKind::Whitespace,
                    range: 2..3
                },
                Token {
                    kind: SyntaxKind::Error,
                    range: 3..4
                },
                Token {
                    kind: SyntaxKind::Name,
                    range: 4..9
                },
            ]
        );
    }

    // == Dumps ================================================================

    /// A dump has one line per token, with a line break's text escaped.
    #[test]
    fn dump_of_a_when_line() {
        let text = "WHEN food_served\n";
        let tokens = scan(text).tokens;
        let dump = token_dump(text, &tokens);
        assert_snapshot!(dump, @r#"
        WhenKw@0..4 "WHEN"
        Whitespace@4..5 " "
        Name@5..16 "food_served"
        LineBreak@16..17 "\n"
        "#);
    }

    /// A stray character dumps as an `Error` line holding its text.
    #[test]
    fn dump_shows_a_stray_character() {
        let text = "DO $glare";
        let tokens = scan(text).tokens;
        let dump = token_dump(text, &tokens);
        assert_snapshot!(dump, @r#"
        DoKw@0..2 "DO"
        Whitespace@2..3 " "
        Error@3..4 "$"
        Name@4..9 "glare"
        "#);
    }
}
