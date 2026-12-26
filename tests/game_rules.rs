//! 本番のラウンドモデルを描画なしで検証する。
//! モード別の判定・得点・記録、ライフと時間の終了境界、再試行と加速を確認する。

#[path = "../src/game_rules.rs"]
mod game_rules;
#[path = "../src/rhythm.rs"]
mod rhythm;

use game_rules::{Judgment, Round};
use rhythm::GameMode;

fn new_round(mode: GameMode) -> Round {
    let mut round = Round::default();
    round.mode = mode;
    round.reset();
    round
}

#[test]
fn all_modes_use_normal_windows_and_reward() {
    for mode in [GameMode::Classic, GameMode::Rhythm, GameMode::Survival] {
        let mut round = new_round(mode);
        assert_eq!(round.judge(10.0), Judgment::Perfect);
        assert_eq!(round.judge(10.01), Judgment::Good);
        assert_eq!(round.judge(26.0), Judgment::Good);
        assert_eq!(round.judge(26.01), Judgment::Miss);
        round.apply(round.judge(10.0));
        assert_eq!(round.score, 100);
        round.apply(round.judge(20.0));
        assert_eq!((round.score, round.combo, round.lives), (150, 2, 3));
    }
}

#[test]
fn normal_combo_multiplier_still_rewards_streaks_and_resets_on_miss() {
    for mode in [GameMode::Classic, GameMode::Rhythm, GameMode::Survival] {
        let mut round = new_round(mode);
        for hit in 1..=15 {
            round.apply(Judgment::Perfect);
            match hit {
                4 => assert_eq!(round.score, 400),
                5 => assert_eq!(round.score, 600),
                10 => assert_eq!(round.score, 1700),
                15 => assert_eq!(round.score, 3300),
                _ => {}
            }
        }
        round.apply(Judgment::Good);
        assert_eq!(round.score, 3500);
        round.apply(Judgment::Miss);
        round.apply(Judgment::Good);
        assert_eq!((round.score, round.combo, round.best_combo), (3550, 1, 16));
    }
}

#[test]
fn survival_passes_thirty_seconds_and_ends_on_third_miss() {
    let mut round = new_round(GameMode::Survival);
    round.tick(31.0);
    assert!(!round.finished);
    assert_eq!(round.elapsed, 31.0);
    round.apply(Judgment::Perfect);
    for lives in [2, 1, 0] {
        round.apply(Judgment::Miss);
        assert_eq!(round.lives, lives);
        assert_eq!(round.finished, lives == 0);
    }
    assert_eq!(round.high_score(), 100);
    round.apply(Judgment::Perfect);
    round.apply(Judgment::Miss);
    round.tick(5.0);
    assert_eq!((round.score, round.lives, round.elapsed), (100, 0, 31.0));
}

#[test]
fn fixed_modes_stop_at_deadline_and_reject_later_scoring() {
    for mode in [GameMode::Classic, GameMode::Rhythm] {
        let mut round = new_round(mode);
        round.tick(29.9);
        assert!(!round.finished);
        round.apply(Judgment::Perfect);
        round.tick(0.2);
        assert!(round.finished);
        assert_eq!((round.time_left, round.elapsed), (0.0, 30.0));
        round.apply(Judgment::Perfect);
        assert_eq!(round.score, 100);
        assert_eq!(round.high_score(), 100);
    }
}

#[test]
fn retry_keeps_mode_and_records_but_resets_chart_and_lives() {
    let mut round = new_round(GameMode::Survival);
    round.pulse_timer = 0.6;
    assert_eq!(round.rhythm.next_due(1.0, 1.0), Some(1.2));
    round.apply(Judgment::Perfect);
    for _ in 0..3 {
        round.apply(Judgment::Miss);
    }
    round.reset();
    assert_eq!(round.mode, GameMode::Survival);
    assert_eq!(round.pulse_timer, 0.0);
    assert_eq!(round.mode.label(), "SURVIVAL");
    assert!(round.mode.description().contains("3 lives"));
    assert_eq!(
        (round.lives, round.score, round.combo, round.elapsed),
        (3, 0, 0, 0.0)
    );
    assert!(!round.finished);
    assert_eq!(round.high_score(), 100);
    assert_eq!(round.rhythm.next_due(1.0, 1.0), Some(1.2));
}

#[test]
fn records_are_separate_for_all_three_modes() {
    let mut round = Round::default();
    for mode in [GameMode::Classic, GameMode::Rhythm, GameMode::Survival] {
        round.mode = mode;
        round.reset();
        for _ in 0..(1 + mode.index()) {
            round.apply(Judgment::Perfect);
        }
        if mode == GameMode::Survival {
            for _ in 0..3 {
                round.apply(Judgment::Miss);
            }
        } else {
            round.tick(30.0);
        }
    }
    let expected = [100, 200, 300];
    for mode in [GameMode::Classic, GameMode::Rhythm, GameMode::Survival] {
        round.mode = mode;
        round.reset();
        assert_eq!(round.high_score(), expected[mode.index()]);
        if mode == GameMode::Survival {
            for _ in 0..3 {
                round.apply(Judgment::Miss);
            }
        } else {
            round.tick(30.0);
        }
        assert_eq!(round.high_score(), expected[mode.index()]);
    }
}

#[test]
fn survival_difficulty_changes_at_ten_seconds_and_is_capped() {
    let mut round = new_round(GameMode::Survival);
    round.tick(9.99);
    assert_eq!(round.pulse_speed(), 220.0);
    assert_eq!(round.pulse_interval(), 1.2);
    round.tick(0.02);
    assert!((round.pulse_speed() - 242.0).abs() < 0.001);
    assert!((round.pulse_interval() - 1.12).abs() < 0.001);
    round.tick(10000.0);
    assert_eq!((round.pulse_speed(), round.pulse_interval()), (440.0, 0.45));
    round.mode = GameMode::Classic;
    assert_eq!((round.pulse_speed(), round.pulse_interval()), (220.0, 1.2));
    round.mode = GameMode::Rhythm;
    assert_eq!((round.pulse_speed(), round.pulse_interval()), (220.0, 1.2));
}

#[test]
fn invalid_values_are_ignored_and_long_runs_saturate_score() {
    let mut round = new_round(GameMode::Survival);
    for value in [f32::NAN, f32::INFINITY, -1.0] {
        round.tick(value);
        assert_eq!(round.elapsed, 0.0);
        assert_eq!(round.judge(value), Judgment::Miss);
    }
    round.score = u32::MAX - 1;
    round.combo = u32::MAX;
    round.apply(Judgment::Perfect);
    assert_eq!((round.score, round.combo), (u32::MAX, u32::MAX));
    assert_eq!(Judgment::Perfect.label(), "PERFECT");
}
