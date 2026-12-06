//! 全モードのラウンド進行、採点と終了条件を扱う。
//! mainから呼ばれる純粋な状態モデルで、時間は経過秒、距離はリングの半径差を使う。描画やI/Oを行わない。

use crate::rhythm::{GameMode, RhythmChart};

pub const GAME_DURATION: f32 = 30.0;
pub const PERFECT_WINDOW: f32 = 10.0;
pub const GOOD_WINDOW: f32 = 26.0;
pub const PULSE_SPEED: f32 = 220.0;
pub const PULSE_INTERVAL: f32 = 1.2;
const MAX_COMBO_MULTIPLIER: u32 = 4;
// サバイバルの仮調整値。10秒ごとに新しく出るパルスだけを速くし、初期ライフは3とする。
const INITIAL_LIVES: u8 = 3;
const LEVEL_SECONDS: f32 = 10.0;
const SPEED_STEP: f32 = 0.1;
const MAX_SPEED_MULTIPLIER: f32 = 2.0;
const INTERVAL_STEP: f32 = 0.08;
const MIN_INTERVAL: f32 = 0.45;

/// 半径差から決まる評価。RISKではGOODの距離もMISSになる。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Judgment {
    Perfect,
    Good,
    Miss,
}

impl Judgment {
    /// 判定表示に使う固定名を返す。
    pub fn label(self) -> &'static str {
        match self {
            Self::Perfect => "PERFECT",
            Self::Good => "GOOD",
            Self::Miss => "MISS",
        }
    }
}

/// 1回のプレイ状態。resetではモード/設定/記録を残し、それ以外を初期化する。
#[derive(Default)]
pub struct Round {
    pub score: u32,
    pub combo: u32,
    pub best_combo: u32,
    pub time_left: f32,
    pub elapsed: f32,
    pub pulse_timer: f32,
    pub mode: GameMode,
    pub risk: bool,
    pub lives: u8,
    pub finished: bool,
    pub rhythm: RhythmChart,
    // ページを開いている間だけ、モード×RISKの有無で記録を保持する。
    high_scores: [[u32; 2]; 3],
}

impl Round {
    /// 同じ選択/設定と全記録を保持し、新しいラウンドを開始する。
    pub fn reset(&mut self) {
        *self = Self {
            mode: self.mode,
            risk: self.risk,
            high_scores: self.high_scores,
            time_left: GAME_DURATION,
            lives: INITIAL_LIVES,
            ..Self::default()
        };
    }

    /// 経過秒を進める。非有限/負のdeltaと終了後の更新は無視する。
    pub fn tick(&mut self, delta: f32) {
        if self.finished || !delta.is_finite() || delta < 0.0 {
            return;
        }
        if self.mode == GameMode::Survival {
            self.elapsed = (self.elapsed + delta).min(f32::MAX);
        } else {
            let used = delta.min(self.time_left.max(0.0));
            self.elapsed += used;
            self.time_left = (self.time_left - delta).max(0.0);
            if self.time_left == 0.0 {
                self.finish();
            }
        }
    }

    /// 有限で非負の半径差を評価する。不正距離はMISSとする。
    pub fn judge(&self, distance: f32) -> Judgment {
        if !distance.is_finite() || distance < 0.0 {
            Judgment::Miss
        } else if distance <= PERFECT_WINDOW {
            Judgment::Perfect
        } else if !self.risk && distance <= GOOD_WINDOW {
            Judgment::Good
        } else {
            Judgment::Miss
        }
    }

    /// 評価を1回反映する。終了後は更新せず、得点/コンボは整数上限で飽和する。
    pub fn apply(&mut self, judgment: Judgment) {
        if self.finished {
            return;
        }
        let base: u32 = match judgment {
            Judgment::Perfect => 100,
            Judgment::Good if !self.risk => 50,
            _ => 0,
        };
        if base == 0 {
            self.combo = 0;
            if self.mode == GameMode::Survival {
                self.lives = self.lives.saturating_sub(1);
                if self.lives == 0 {
                    self.finish();
                }
            }
        } else {
            self.combo = self.combo.saturating_add(1);
            self.best_combo = self.best_combo.max(self.combo);
            let reward = base * self.combo_multiplier() * if self.risk { 2 } else { 1 };
            self.score = self.score.saturating_add(reward);
        }
    }

    /// 現在のコンボに対応する既存の倍率を返す。
    pub fn combo_multiplier(&self) -> u32 {
        (1 + self.combo / 5).min(MAX_COMBO_MULTIPLIER)
    }

    /// 現在のモードと設定の最高点を返す。
    pub fn high_score(&self) -> u32 {
        self.high_scores[self.mode.index()][usize::from(self.risk)]
    }

    fn finish(&mut self) {
        self.finished = true;
        let record = &mut self.high_scores[self.mode.index()][usize::from(self.risk)];
        *record = (*record).max(self.score);
    }

    fn level(&self) -> f32 {
        (self.elapsed / LEVEL_SECONDS).floor().min(10.0)
    }

    /// 新規パルスの移動速度を半径単位/秒で返す。既存パルスの速度は変更しない。
    pub fn pulse_speed(&self) -> f32 {
        if self.mode == GameMode::Survival {
            PULSE_SPEED * (1.0 + self.level() * SPEED_STEP).min(MAX_SPEED_MULTIPLIER)
        } else {
            PULSE_SPEED
        }
    }

    /// 新規パルス間の秒数を返す。
    pub fn pulse_interval(&self) -> f32 {
        if self.mode == GameMode::Survival {
            (PULSE_INTERVAL - self.level() * INTERVAL_STEP).max(MIN_INTERVAL)
        } else {
            PULSE_INTERVAL
        }
    }

    /// HUD/結果/共有で使う設定名を返す。
    pub fn risk_label(&self) -> &'static str {
        if self.risk {
            "RISK ON / PERFECT x2"
        } else {
            "RISK OFF"
        }
    }
}
