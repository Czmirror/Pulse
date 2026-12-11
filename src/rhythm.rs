//! リズムモードの固定譜面を、ラウンド開始からの秒数で供給する。
//! mainから呼ばれ、描画・音声・外部I/Oには依存しない。テストは到達時刻と再開時の重複を確認する。

/// ラウンド開始前に選び、プレイ中は変更しないゲーム形式。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GameMode {
    #[default]
    Classic,
    Rhythm,
    Survival,
}

impl GameMode {
    /// モード別の実行中ハイスコアを参照する添字を返す。
    pub fn index(self) -> usize {
        match self {
            Self::Classic => 0,
            Self::Rhythm => 1,
            Self::Survival => 2,
        }
    }

    /// 画面と共有文で使うモード名を返す。
    pub fn label(self) -> &'static str {
        match self {
            Self::Classic => "CLASSIC",
            Self::Rhythm => "RHYTHM",
            Self::Survival => "SURVIVAL",
        }
    }

    /// タイトルの操作説明を返す。
    pub fn description(self) -> &'static str {
        match self {
            Self::Classic => "Steady pulses / 30 seconds",
            Self::Rhythm => "Follow the pattern / 30 seconds",
            Self::Survival => "3 lives / survive the rising tempo",
        }
    }
}

// 譜面の仮調整値。最短間隔は判定窓が重ならず、連打できる0.4秒とする。
const STEP_SECONDS: f32 = 0.4;
const FIRST_HIT_SECONDS: f32 = 1.2;
const STEADY_END_STEP: usize = 20;
const DOUBLES_END_STEP: usize = 40;
const TOTAL_STEPS: usize = 71;
const STEADY_PATTERN: [bool; 2] = [true, false];
const DOUBLES_PATTERN: [bool; 8] = [true, false, true, true, false, false, true, false];
const FINALE_PATTERN: [bool; 8] = [true, true, true, false, true, false, true, true];

/// 1ラウンドの読み取り位置。リトライ時にはDefaultで先頭へ戻す。
#[derive(Default)]
pub struct RhythmChart {
    next_step: usize,
}

impl RhythmChart {
    /// 出現済みでない次のパルスの到達時刻（開始からの秒数）を返す。
    /// elapsedは経過秒、travelは外周から判定位置までの移動秒数。遅いフレームでは繰り返し呼び、全件取り出す。
    /// 非有限値や負の時刻では位置を進めずNoneを返す。譜面の終端でもNoneとなる。
    pub fn next_due(&mut self, elapsed: f32, travel: f32) -> Option<f32> {
        if !elapsed.is_finite() || !travel.is_finite() || elapsed < 0.0 || travel < 0.0 {
            return None;
        }
        while self.next_step < TOTAL_STEPS {
            let step = self.next_step;
            let hit_at = FIRST_HIT_SECONDS + step as f32 * STEP_SECONDS;
            if elapsed < hit_at - travel {
                return None;
            }
            self.next_step += 1;
            let active = if step < STEADY_END_STEP {
                STEADY_PATTERN[step % STEADY_PATTERN.len()]
            } else if step < DOUBLES_END_STEP {
                DOUBLES_PATTERN[(step - STEADY_END_STEP) % DOUBLES_PATTERN.len()]
            } else {
                FINALE_PATTERN[(step - DOUBLES_END_STEP) % FINALE_PATTERN.len()]
            };
            if active {
                return Some(hit_at);
            }
        }
        None
    }

    /// HUDで表示する現在のフレーズを返す。境界はリングの到達時刻に合わせる。
    pub fn section(elapsed: f32) -> &'static str {
        if elapsed < FIRST_HIT_SECONDS + STEADY_END_STEP as f32 * STEP_SECONDS {
            "RHYTHM / STEADY"
        } else if elapsed < FIRST_HIT_SECONDS + DOUBLES_END_STEP as f32 * STEP_SECONDS {
            "RHYTHM / DOUBLES"
        } else {
            "RHYTHM / FINALE"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn collect_at_frame_rate(fps: f32) -> Vec<f32> {
        let mut chart = RhythmChart::default();
        let mut hits = Vec::new();
        for frame in 0..=(30.0 * fps) as usize {
            while let Some(hit) = chart.next_due(frame as f32 / fps, 200.0 / 220.0) {
                hits.push(hit);
            }
        }
        hits
    }

    #[test]
    fn first_pulse_waits_until_visible_and_is_emitted_once() {
        let mut chart = RhythmChart::default();
        assert_eq!(chart.next_due(0.199, 1.0), None);
        assert_eq!(chart.next_due(0.201, 1.0), Some(1.2));
        assert_eq!(chart.next_due(0.201, 1.0), None);
    }

    #[test]
    fn fixed_chart_is_identical_at_different_frame_rates() {
        let hits = collect_at_frame_rate(60.0);
        assert_eq!(hits, collect_at_frame_rate(30.0));
        assert_eq!(hits, collect_at_frame_rate(144.0));
        assert_eq!(hits.len(), 44);
        assert!(hits.windows(2).all(|w| w[1] - w[0] >= 0.399));
        assert!(hits.last().unwrap() + 26.0 / 220.0 < 30.0);
        let opening: Vec<_> = hits
            .iter()
            .take(4)
            .map(|x| (x * 10.0).round() as i32)
            .collect();
        assert_eq!(opening, [12, 20, 28, 36]);
        let doubles: Vec<_> = hits
            .iter()
            .filter(|x| **x >= 9.1 && **x < 12.3)
            .map(|x| (x * 10.0).round() as i32)
            .collect();
        assert_eq!(doubles, [92, 100, 104, 116]);
        let finale: Vec<_> = hits
            .iter()
            .filter(|x| **x >= 17.1 && **x < 20.3)
            .map(|x| (x * 10.0).round() as i32)
            .collect();
        assert_eq!(finale, [172, 176, 180, 188, 196, 200]);
    }

    #[test]
    fn skipped_frames_drain_all_notes_without_duplicates() {
        let mut chart = RhythmChart::default();
        let mut hits = Vec::new();
        while let Some(hit) = chart.next_due(30.0, 1.0) {
            hits.push(hit);
        }
        assert_eq!(hits, collect_at_frame_rate(60.0));
        assert_eq!(chart.next_due(31.0, 1.0), None);
    }

    #[test]
    fn invalid_times_do_not_consume_chart_and_reset_replays_it() {
        let mut chart = RhythmChart::default();
        for (elapsed, travel) in [
            (f32::NAN, 1.0),
            (1.0, f32::INFINITY),
            (-1.0, 1.0),
            (1.0, -1.0),
        ] {
            assert_eq!(chart.next_due(elapsed, travel), None);
        }
        assert_eq!(chart.next_due(1.0, 1.0), Some(1.2));
        chart = RhythmChart::default();
        assert_eq!(chart.next_due(1.0, 1.0), Some(1.2));
    }

    #[test]
    fn sections_change_at_hit_boundaries_and_records_have_distinct_slots() {
        assert_eq!(RhythmChart::section(9.19), "RHYTHM / STEADY");
        assert_eq!(RhythmChart::section(9.21), "RHYTHM / DOUBLES");
        assert_eq!(RhythmChart::section(17.21), "RHYTHM / FINALE");
        assert_ne!(GameMode::Classic.index(), GameMode::Rhythm.index());
    }
}
