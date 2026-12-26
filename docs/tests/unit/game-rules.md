# ラウンドモデルの単体試験

対象は`src/game_rules.rs`。`tests/game_rules.rs`が本番モデルを直接呼ぶ。入力値/期待値はテストコードを正本とする。

| 観点 | 対応するテスト | 結果 |
| --- | --- | --- |
| 3モード共通の通常判定・得点・GOODでライフ保持 | all_modes_use_normal_windows_and_reward | 成功 |
| コンボ倍率の境界・上限とMISSで倍率を戻す | normal_combo_multiplier_still_rewards_streaks_and_resets_on_miss | 成功 |
| 30秒超の生存、ライフ0、終了後更新拒否 | survival_passes_thirty_seconds_and_ends_on_third_miss | 成功 |
| 固定時間の終了境界と追加得点拒否 | fixed_modes_stop_at_deadline_and_reject_later_scoring | 成功 |
| リトライでモード/記録保持、譜面/ライフ初期化 | retry_keeps_mode_and_records_but_resets_chart_and_lives | 成功 |
| 3モードの最高点分離・低得点で更新しない | records_are_separate_for_all_three_modes | 成功 |
| 10秒境界と加速上限、他モードは加速しない | survival_difficulty_changes_at_ten_seconds_and_is_capped | 成功 |
| 不正時刻/距離、長時間の整数飽和 | invalid_values_are_ignored_and_long_runs_saturate_score | 成功 |

コマンドはREADMEに記載。8件と既存譜面5件の計13件が成功。描画・実機タッチは別途機能試験とする。

## main 統合後の確認（2026-12-27）

上の13件を再実行し、全件成功。さらに `src/main.rs` の `judgment_tests` で実際の Bevy の更新順と表示を検証した。各ケースの入力値はテストコードを参照する。

| 観点 | 対応するテスト | 結果 |
| --- | --- | --- |
| 見逃しと遅い入力が同時ならライフを1だけ失う。最後の見逃しで結果が確定する | survival_does_not_double_charge_a_late_tap_or_score_after_the_last_life | 成功 |
| 早い入力でも3回で終了する | three_early_taps_end_survival_before_the_first_hit | 成功 |
| 出現済みリングの速度を維持し、加速後も30秒を超えて入力できる | survival_keeps_in_flight_speed_and_continues_past_thirty_seconds | 成功 |
| 共有文で生存秒を表示するのはサバイバルだけ | only_survival_shares_elapsed_time | 成功 |
| 大きな得点・秒数・コンボの全文と文字サイズ | long_survival_hud_keeps_full_numbers_in_compact_sizes | 成功 |

従来の低速フレーム、見逃しの順序、時間切れを扱う4件も成功。譜面5件は両方の試験に含まれるため重複計上しない。
