# 固定譜面の単体試験

対象: `src/rhythm.rs`。仕様はREADMEのAC2/AC3、計画は`docs/work/rhythm-mode/plan.md`。2026-12-05更新。

| ID | 観点 | 対応するtest | 結果 |
| --- | --- | --- | --- |
| UT1 | 初回出現の直前・直後と同じ時刻の再呼び出し | first_pulse_waits_until_visible_and_is_emitted_once | 成功 |
| UT2 | 30/60/144fpsで同一44音、最短間隔、30秒内の最終判定 | fixed_chart_is_identical_at_different_frame_rates | 成功 |
| UT3 | 大きく飛んだ時刻で全音を取得、終端で重複しない | skipped_frames_drain_all_notes_without_duplicates | 成功 |
| UT4 | NaN/無限/負時刻を消費せず拒否、初期化で再試行 | invalid_times_do_not_consume_chart_and_reset_replays_it | 成功 |
| UT5 | フレーズ境界とモード別記録の添字 | sections_change_at_hit_boundaries_and_records_have_distinct_slots | 成功 |
| UT6 | 20fps で1音目のみ入力する。次の音でコンボが切れ、43音の見送りが各1回のミスになり、判定表示が重ならない | slow_frames_still_break_the_combo_and_judge_every_note_once | 成功 |

UT1〜5 は `rustc --edition 2021 --test src/rhythm.rs -o /private/tmp/pulse-rhythm-tests` と生成したテストで確認する。UT6 は描画なしで Bevy の判定処理を動かすため、ネイティブ環境で `cargo test --locked --bin pulse` を使う。入力値・期待値はテストコードを正本とする。描画・実際の音声出力・実機タッチはこの試験の対象外。
