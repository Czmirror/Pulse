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
