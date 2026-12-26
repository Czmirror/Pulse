//! Pulse の Bevy アプリを起動し、入力と描画をラウンドの進行に接続する。
//! 移動は秒単位で扱い、採点と終了判定は Round、音の再生は audio に委ねる。

mod audio;
mod game_rules;
mod rhythm;

use game_rules::{Judgment, Round, GOOD_WINDOW, INITIAL_LIVES, PULSE_SPEED};
use rhythm::{GameMode, RhythmChart};

use audio::{AudioConfig, AudioPlugin, PlaySoundEffect, SetSfxVolume, SoundEffect};
use bevy::{
    prelude::*,
    render::{camera::ScalingMode, mesh::Indices},
    ui::{FocusPolicy, RelativeCursorPosition},
    window::WindowResolution,
};

// ── Constants ────────────────────────────────────────────────────────────────

const TARGET_RADIUS: f32 = 60.0;
const TARGET_THICKNESS: f32 = 4.0;
const PULSE_START_RADIUS: f32 = 260.0;

const COMBO_MILESTONE: u32 = 5;
const COMBO_PULSE_DURATION: f32 = 0.24;
const COMBO_BREAK_DURATION: f32 = 0.32;

#[cfg(any(target_arch = "wasm32", test))]
const GAME_URL: &str = "https://czmirror.github.io/Pulse/";

// リングの座標系は480pxの正方形を基準にする。
const DESIGN_SIZE: f32 = 480.0;
const RING_SEGMENTS: u32 = 96;
// ターゲットとパルスを同じ量だけ広げ、リングが重なる判定位置は変えない。
const RING_DISPLAY_OFFSET: f32 = 28.0;
const SPACE_SM: f32 = 8.0;
const SPACE_MD: f32 = 16.0;
const SPACE_LG: f32 = 24.0;
const CONTROL_HEIGHT: f32 = 48.0;
const LABEL_SIZE: f32 = 16.0;
const BODY_SIZE: f32 = 18.0;
const DISPLAY_SIZE: f32 = 64.0;

const BG_COLOR: Color = Color::srgb(0.014, 0.020, 0.064);
const SURFACE: Color = Color::srgb(0.051, 0.064, 0.136);
const SURFACE_HOVER: Color = Color::srgb(0.090, 0.115, 0.232);
const BORDER: Color = Color::srgb(0.38, 0.42, 0.80);
const INK: Color = Color::srgb(235.0 / 255.0, 250.0 / 255.0, 1.0);
const MUTED: Color = Color::srgb(0.70, 0.75, 0.93);
const ACCENT: Color = Color::srgb(0.21, 0.91, 1.0);
const CYAN_GLOW: Color = Color::srgba(0.04, 0.79, 1.0, 0.33);
const TARGET_COLOR: Color = INK;
const PULSE_COLOR: Color = ACCENT;
const TARGET_GLOW: Color = Color::srgba(0.32, 0.37, 1.0, 0.38);
const PERFECT_COLOR: Color = Color::srgb(1.0, 0.73, 0.49);
const GOOD_COLOR: Color = Color::srgb(0.3, 1.0, 0.5);
const MISS_COLOR: Color = Color::srgb(1.0, 0.3, 0.3);

const PRIMARY_HOVER: Color = Color::srgb(0.55, 0.96, 1.0);
const PRIMARY_PRESS: Color = Color::srgb(0.15, 0.74, 0.85);
const SELECTED: Color = Color::srgb(0.18, 0.19, 0.45);
const VIOLET: Color = Color::srgb(0.72, 0.69, 1.0);
// 3つのモード名を320px幅でも1行に収めるための仮の表示幅。
const TITLE_WIDTH: Val = Val::Percent(92.0);
const PANEL_LIMIT: Val = Val::Px(360.0);
const CORAL: Color = Color::srgb(1.0, 0.54, 0.64);
const CORAL_GLOW: Color = Color::srgba(1.0, 0.23, 0.41, 0.40);
const SURVIVAL_SELECTED: Color = Color::srgb(0.32, 0.105, 0.22);

// 操作領域はボタンと同じ高さを確保し、中央の細い線だけを音量の目盛りにする。
const VOL_TRACK_HEIGHT: f32 = 8.0;
// 100%でも目盛りの横幅が変わらないよう、数値欄の幅を固定する。
const VOL_VALUE_WIDTH: f32 = 48.0;
const VOL_KNOB_SIZE: f32 = 18.0;
const VOL_SLIDER_TRACK: Color = BORDER;
const VOL_SLIDER_HOVER: Color = SURFACE_HOVER;
const VOL_SLIDER_PRESS: Color = BG_COLOR;
const VOL_SLIDER_FILL: Color = ACCENT;
const VOL_SLIDER_KNOB: Color = INK;

// ── States ───────────────────────────────────────────────────────────────────

#[derive(States, Debug, Clone, PartialEq, Eq, Hash, Default)]
enum AppState {
    #[default]
    Title,
    Playing,
    GameOver,
}

// ── Resources ────────────────────────────────────────────────────────────────

#[derive(Resource, Default, Deref, DerefMut)]
struct GameData(Round);

#[derive(Resource, Default)]
struct ComboDisplayFx {
    last_combo:  u32,
    pulse_timer: f32,
    break_timer: f32,
    broken_from: u32,
}

// ── Components ───────────────────────────────────────────────────────────────

#[derive(Component)]
struct Pulse {
    radius: f32,
    missed: bool,
    // ラウンド開始からの到達秒。CLASSICは従来の相対移動を使うためNoneとなる。
    hit_at: Option<f32>,
    // 出現時に固定する半径単位/秒。サバイバルの加速は次のパルスから適用する。
    speed: f32,
}

#[derive(Component)]
struct JudgmentText { timer: f32 }

#[derive(Component)] struct ScoreText;
#[derive(Component)] struct ComboText;
#[derive(Component)] struct ComboSubText;
#[derive(Component)] struct TimerText;
#[derive(Component)] struct TitleScreen;
#[derive(Component)] struct TitleLogo;
#[derive(Component)] struct GameOverScreen;
#[derive(Component)] struct HudRoot;
#[derive(Component)] struct TargetRing;
#[derive(Component)] struct RetryButton;
#[derive(Component)] struct StartButton;
#[derive(Component)] struct ModeButton(GameMode);
#[derive(Component)] struct ModeDescription;
#[derive(Component)] struct ModeText;
#[derive(Component)] struct LifeSegment(u8);
#[derive(Component)] struct MenuButton;
#[derive(Component)] struct MissFlashOverlay;

// タイトル画面の SFX 音量スライダー
#[derive(Component)] struct VolumeDisplay;
#[derive(Component)] struct VolumeRow;
#[derive(Component)] struct VolumeSlider;
#[derive(Component)] struct VolumeSliderFill;

#[cfg(target_arch = "wasm32")]
#[derive(Component)]
struct ShareButton;

// ── App ──────────────────────────────────────────────────────────────────────

#[derive(Resource)]
struct DisplayFont(Handle<Font>);

impl DisplayFont {
    fn at(&self, size: f32) -> TextFont {
        TextFont { font: self.0.clone(), font_size: size, ..default() }
    }
}

fn main() {
    let mut app = App::new();

    let window_plugin = WindowPlugin {
        primary_window: Some(Window {
            title: "Pulse".into(),
            resolution: WindowResolution::new(DESIGN_SIZE, DESIGN_SIZE),
            canvas: Some("#bevy-canvas".into()),
            fit_canvas_to_parent: true,
            prevent_default_event_handling: true,
            ..default()
        }),
        ..default()
    };

    // WASM では native.rs の AudioPlayer が一切生成されないため
    // bevy_audio は実質 no-op。disable() は型不一致でパニックする恐れが
    // あるため使わず、両プラットフォームで同一の DefaultPlugins を使う。
    app.add_plugins(DefaultPlugins.set(window_plugin));
    let display_font = Font::try_from_bytes(include_bytes!("../assets/fonts/Inter-Regular.ttf").to_vec())
        .expect("bundled Inter font must be valid");
    let display_font = app.world_mut().resource_mut::<Assets<Font>>().add(display_font);
    app.insert_resource(DisplayFont(display_font));

    app.add_plugins(AudioPlugin)
        .insert_resource(ClearColor(BG_COLOR))
        .init_resource::<GameData>()
        .init_resource::<ComboDisplayFx>()
        .init_state::<AppState>()
        // Title
        .add_systems(Startup, setup_camera)
        .add_systems(OnEnter(AppState::Title), setup_title)
        .add_systems(OnExit(AppState::Title), despawn_with::<TitleScreen>)
        .add_systems(
            Update,
            (
                title_input,
                fit_title_logo,
                mode_button_visual.after(title_input),
                title_volume_slider,
                update_volume_slider_display,
                volume_slider_visual,
                primary_button_visual::<StartButton>,
            )
                .run_if(in_state(AppState::Title)),
        )
        // Playing
        .add_systems(OnEnter(AppState::Playing), setup_game)
        .add_systems(OnExit(AppState::Playing), cleanup_game)
        .add_systems(
            Update,
            (
                tick_timer,
                spawn_pulses,
                move_pulses,
                judge_pulses,
                finish_round,
                update_hud,
                update_mode_text,
                animate_combo_display,
                update_judgment_texts,
            )
                .chain()
                .run_if(in_state(AppState::Playing)),
        )
        // GameOver
        .add_systems(OnEnter(AppState::GameOver), setup_game_over)
        .add_systems(OnExit(AppState::GameOver), despawn_with::<GameOverScreen>)
        .add_systems(
            Update,
            (game_over_input, primary_button_visual::<RetryButton>, secondary_button_visual::<MenuButton>)
                .run_if(in_state(AppState::GameOver)),
        );

    #[cfg(target_arch = "wasm32")]
    app.add_systems(
        Update,
        (share_button_system, secondary_button_visual::<ShareButton>).run_if(in_state(AppState::GameOver)),
    );

    #[cfg(target_arch = "wasm32")]
    app.add_systems(Update, sync_canvas_ui_scale).add_systems(
        PreUpdate,
        sync_canvas_cursor.before(bevy::ui::UiSystem::Focus),
    );

    app.run();
}

// ── Helpers ──────────────────────────────────────────────────────────────────

fn despawn_with<T: Component>(mut commands: Commands, q: Query<Entity, With<T>>) {
    for e in &q { commands.entity(e).despawn_recursive(); }
}

fn setup_camera(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        OrthographicProjection {
            // 正方形や横持ちでも判定テキストと画面下のフレーズ名を分ける。
            scaling_mode: ScalingMode::AutoMin { min_width: DESIGN_SIZE, min_height: 600.0 },
            ..OrthographicProjection::default_2d()
        },
    ));
}

#[cfg(target_arch = "wasm32")]
fn browser_canvas(window: &web_sys::Window) -> Option<web_sys::Element> {
    window.document()?.get_element_by_id("bevy-canvas")
}

#[cfg(target_arch = "wasm32")]
fn sync_canvas_cursor(
    mut moved: EventReader<bevy::window::CursorMoved>,
    mut windows: Query<(Entity, &mut Window), With<bevy::window::PrimaryWindow>>,
) {
    let Ok((entity, mut window)) = windows.get_single_mut() else { return };
    let Some(cursor) = moved.read().filter(|event| event.window == entity).last() else { return };
    let Some(browser) = web_sys::window() else { return };
    let Some(canvas) = browser_canvas(&browser) else { return };
    let css_width = f64::from(canvas.client_width());
    if css_width <= 0.0 || window.physical_cursor_position().is_none() {
        return;
    }

    // ブラウザの報告するDPRと描画バッファの倍率が違う場合は、
    // BevyのUIが使うバッファ座標にカーソル位置を合わせる。
    let buffer_ratio = f64::from(window.physical_width()) / css_width;
    let correction = buffer_ratio / browser.device_pixel_ratio();
    if correction.is_finite() && (correction - 1.0).abs() > 0.02 {
        let position = cursor.position.as_dvec2() * f64::from(window.scale_factor()) * correction;
        window.set_physical_cursor_position(Some(position));
    }
}

#[cfg(target_arch = "wasm32")]
fn sync_canvas_ui_scale(
    windows: Query<&Window, (With<bevy::window::PrimaryWindow>, Changed<Window>)>,
    mut ui_scale: ResMut<UiScale>,
) {
    let Ok(window) = windows.get_single() else { return };
    let Some(canvas) = web_sys::window().as_ref().and_then(browser_canvas)
    else {
        return;
    };
    let css_width = canvas.client_width() as f32;
    if css_width <= 0.0 {
        return;
    }

    // CSSで縮めたキャンバスに合わせ、UIの1単位を画面上の1 CSS pxにそろえる。
    let scale = window.width() / css_width;
    if scale > 0.0 && (ui_scale.0 - scale).abs() >= 0.01 {
        ui_scale.0 = scale;
    }
}

fn annulus_mesh(radius: f32, thickness: f32) -> Mesh {
    let radius = radius + RING_DISPLAY_OFFSET;
    let inner = (radius - thickness * 0.5).max(0.0);
    let outer = radius + thickness * 0.5;
    Annulus::new(inner, outer).mesh().resolution(RING_SEGMENTS).build()
}

// 96分割の円周から、6区画ごとに最後の2区画を外して破線を描く。
fn target_dash_mesh(thickness: f32) -> Mesh {
    let mut mesh = annulus_mesh(TARGET_RADIUS, thickness);
    let indices = (0..RING_SEGMENTS)
        .filter(|segment| segment % 6 < 4)
        .flat_map(|segment| {
            let inner = segment * 2;
            [inner, inner + 1, inner + 3, inner + 3, inner + 2, inner]
        })
        .collect();
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

fn glow(color: Color, blur: f32) -> BoxShadow {
    BoxShadow {
        color,
        x_offset: Val::ZERO,
        y_offset: Val::ZERO,
        blur_radius: Val::Px(blur),
        ..default()
    }
}

fn spawn_judgment_text(commands: &mut Commands, label: &str, color: Color) {
    commands.spawn((
        Text2d::new(label),
        // 判定ごとに一定のサイズで描き、アニメーション中の字形の再生成を防ぐ。
        TextFont { font_size: if label == "PERFECT" { 48.0 } else { 40.0 }, ..default() },
        TextColor(color),
        Transform::from_xyz(0.0, -188.0, 10.0),
        JudgmentText { timer: 0.8 },
    ));
}

enum ButtonStyle {
    Primary,
    Mode,
    Secondary,
}

fn spawn_button<M: Component>(
    parent: &mut ChildBuilder,
    label: &str,
    font: &DisplayFont,
    style: ButtonStyle,
    marker: M,
) {
    let primary = matches!(style, ButtonStyle::Primary);
    let (bg, border, ink, size) = match style {
        ButtonStyle::Primary => (ACCENT, ACCENT, BG_COLOR, 21.0),
        ButtonStyle::Mode => (SURFACE, BORDER, INK, LABEL_SIZE),
        ButtonStyle::Secondary => (SURFACE, BORDER, INK, LABEL_SIZE),
    };
    let mut button = parent
        .spawn((
            Button,
            Node {
                width: Val::Percent(100.0),
                min_height: Val::Px(if primary { 54.0 } else { CONTROL_HEIGHT }),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(bg),
            BorderColor(border),
            BorderRadius::all(Val::Px(12.0)),
            marker,
        ));
    if primary {
        button.insert(glow(Color::srgba(0.04, 0.79, 1.0, 0.20), 12.0));
    }
    // ラベル上の入力も親のボタンに届ける。
    button.with_child((Text::new(label), font.at(size), TextColor(ink), FocusPolicy::Pass));
}

// ── Title ────────────────────────────────────────────────────────────────────

// 横持ちではロゴだけを縮め、説明と操作領域は縦持ちの大きさを保つ。
fn fit_title_logo(
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    scale: Res<UiScale>,
    mut logos: Query<&mut TextFont, With<TitleLogo>>,
) {
    let Ok(window) = windows.get_single() else { return };
    let height = window.height() / scale.0;
    let size = if height < 350.0 { 32.0 } else if height < 460.0 { 44.0 } else { DISPLAY_SIZE };
    for mut logo in &mut logos {
        if logo.font_size != size { logo.font_size = size; }
    }
}

fn setup_title(mut commands: Commands, config: Res<AudioConfig>, font: Res<DisplayFont>, data: Res<GameData>) {
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: Val::Vh(1.6),
                ..default()
            },
            TitleScreen,
        ))
        .with_children(|p| {
            p.spawn(Node {
                width: Val::Percent(100.0),
                height: Val::Vh(29.0),
                min_height: Val::Px(76.0),
                max_height: Val::Px(224.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_children(|brand| {
                for (height, color, halo) in [(100.0, BORDER, TARGET_GLOW), (78.0, ACCENT, CYAN_GLOW)] {
                    brand.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            top: Val::Percent((100.0 - height) / 2.0),
                            height: Val::Percent(height),
                            aspect_ratio: Some(1.0),
                            border: UiRect::all(Val::Px(2.0)),
                            ..default()
                        },
                        BackgroundColor(BG_COLOR),
                        BorderColor(color),
                        BorderRadius::MAX,
                        glow(halo, 12.0),
                    ));
                }
                // アーチの中の波形。背の低い画面でもロゴと重ならないよう高さに追従する。
                brand.spawn(Node {
                    position_type: PositionType::Absolute,
                    top: Val::Percent(21.0),
                    height: Val::Percent(22.0),
                    column_gap: Val::Px(5.0),
                    align_items: AlignItems::Center,
                    ..default()
                }).with_children(|wave| {
                    for height in [18.0, 44.0, 72.0, 34.0, 100.0, 60.0, 26.0] {
                        wave.spawn((
                            Node { width: Val::Px(4.0), height: Val::Percent(height), ..default() },
                            BackgroundColor(if height < 40.0 { VIOLET } else { ACCENT }),
                            BorderRadius::MAX,
                        ));
                    }
                });
                brand.spawn((
                    Text::new("PULSE"),
                    TitleLogo,
                    font.at(DISPLAY_SIZE),
                    TextColor(INK),
                    BackgroundColor(BG_COLOR),
                    BorderRadius::all(Val::Px(SPACE_MD)),
                    Node {
                        position_type: PositionType::Absolute,
                        bottom: Val::ZERO,
                        padding: UiRect::horizontal(Val::Px(SPACE_SM)),
                        ..default()
                    },
                ));
            });
            p.spawn((
                Text::new("Tap when the rings align"),
                font.at(BODY_SIZE),
                TextColor(MUTED),
                TextLayout::new_with_justify(JustifyText::Center),
            ));
            p.spawn(Node {
                width: TITLE_WIDTH,
                max_width: PANEL_LIMIT,
                column_gap: Val::Px(SPACE_SM),
                ..default()
            }).with_children(|row| {
                for mode in [GameMode::Classic, GameMode::Rhythm, GameMode::Survival] {
                    row.spawn(Node { flex_basis: Val::ZERO, flex_grow: 1.0, min_width: Val::ZERO, ..default() })
                        .with_children(|cell| spawn_button(cell, mode.label(), &font, ButtonStyle::Mode, ModeButton(mode)));
                }
            });
            p.spawn((
                Text::new(data.mode.description()), font.at(LABEL_SIZE), TextColor(VIOLET),
                TextLayout::new_with_justify(JustifyText::Center),
                Node { width: TITLE_WIDTH, max_width: PANEL_LIMIT, ..default() },
                ModeDescription,
            ));
            p.spawn(Node {
                width: TITLE_WIDTH,
                max_width: PANEL_LIMIT,
                margin: UiRect::top(Val::Px(SPACE_SM)),
                ..default()
            })
            .with_children(|row| spawn_button(row, "START", &font, ButtonStyle::Primary, StartButton));

            spawn_volume_row(p, &font, config.volume);
        });
}

// 行全体で開始操作を遮り、中央のスライダーだけが音量を変更する。
fn spawn_volume_row(parent: &mut ChildBuilder, font: &DisplayFont, volume: f32) {
    parent
        .spawn((
            Node {
                width: TITLE_WIDTH,
                max_width: PANEL_LIMIT,
                min_height: Val::Px(CONTROL_HEIGHT),
                align_items: AlignItems::Center,
                column_gap: Val::Px(SPACE_SM),
                padding: UiRect::horizontal(Val::Px(SPACE_MD)),
                margin: UiRect::top(Val::Vh(2.0)),
                ..default()
            },
            Interaction::default(),
            BackgroundColor(SURFACE),
            BorderRadius::all(Val::Px(12.0)),
            VolumeRow,
        ))
        .with_children(|row| {
            row.spawn((Text::new("SFX"), font.at(LABEL_SIZE), TextColor(MUTED)));
            row.spawn((
                Button,
                // 行の押下判定にも同じ入力を届ける。
                FocusPolicy::Pass,
                Node {
                    flex_grow: 1.0,
                    height: Val::Px(CONTROL_HEIGHT),
                    // 両端でもつまみ全体を押せるよう、入力領域を目盛りより広くする。
                    padding: UiRect::horizontal(Val::Px(VOL_KNOB_SIZE / 2.0)),
                    align_items: AlignItems::Center,
                    ..default()
                },
                VolumeSlider,
            ))
            .with_children(|slider| spawn_volume_track(slider, volume));
            row.spawn((
                Text::new(format!("{:.0}%", volume * 100.0)),
                font.at(LABEL_SIZE),
                TextColor(INK),
                TextLayout::new_with_justify(JustifyText::Right),
                Node {
                    width: Val::Px(VOL_VALUE_WIDTH),
                    ..default()
                },
                VolumeDisplay,
            ));
        });
}

fn spawn_volume_track(slider: &mut ChildBuilder, volume: f32) {
    slider
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(VOL_TRACK_HEIGHT),
                ..default()
            },
            RelativeCursorPosition::default(),
            BackgroundColor(VOL_SLIDER_TRACK),
            BorderRadius::MAX,
        ))
        .with_children(|track| {
            // 塗りの右端につまみの中心を固定し、別々の位置計算によるずれを防ぐ。
            track
                .spawn((
                    Node {
                        width: Val::Percent(volume * 100.0),
                        height: Val::Percent(100.0),
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(VOL_SLIDER_FILL),
                    BorderRadius::MAX,
                    VolumeSliderFill,
                ))
                .with_child((
                    Node {
                        position_type: PositionType::Absolute,
                        right: Val::Px(-VOL_KNOB_SIZE / 2.0),
                        width: Val::Px(VOL_KNOB_SIZE),
                        height: Val::Px(VOL_KNOB_SIZE),
                        ..default()
                    },
                    BackgroundColor(VOL_SLIDER_KNOB),
                    BorderRadius::MAX,
                ));
        });
}

fn title_input(
    mouse: Res<ButtonInput<MouseButton>>,
    touch: Res<Touches>,
    keys: Res<ButtonInput<KeyCode>>,
    volume_row: Query<&Interaction, With<VolumeRow>>,
    modes: Query<(&Interaction, &ModeButton)>,
    mut next: ResMut<NextState<AppState>>,
    mut data: ResMut<GameData>,
) {
    let mut selecting = false;
    for (interaction, button) in &modes {
        if *interaction == Interaction::Pressed {
            data.mode = button.0;
            selecting = true;
        }
    }
    if keys.just_pressed(KeyCode::Digit1) || keys.just_pressed(KeyCode::ArrowLeft) {
        data.mode = GameMode::Classic;
        selecting = true;
    }
    if keys.just_pressed(KeyCode::Digit2) || keys.just_pressed(KeyCode::ArrowRight) {
        data.mode = GameMode::Rhythm;
        selecting = true;
    }
    if keys.just_pressed(KeyCode::Digit3) {
        data.mode = GameMode::Survival;
        selecting = true;
    }
    if selecting || volume_row.iter().any(|i| *i == Interaction::Pressed) {
        return;
    }
    if mouse.just_pressed(MouseButton::Left) || touch.any_just_pressed()
        || keys.just_pressed(KeyCode::Space) || keys.just_pressed(KeyCode::Enter)
    {
        data.reset();
        next.set(AppState::Playing);
    }
}

fn mode_button_visual(
    data: Res<GameData>,
    mut buttons: Query<(&ModeButton, &Interaction, &mut BackgroundColor, &mut BorderColor, &mut Node)>,
    mut description: Query<(&mut Text, &mut TextColor), With<ModeDescription>>,
) {
    let (fill, accent) = if data.mode == GameMode::Survival {
        (SURVIVAL_SELECTED, CORAL)
    } else {
        (SELECTED, VIOLET)
    };
    for (button, interaction, mut bg, mut border, mut node) in &mut buttons {
        let selected = button.0 == data.mode;
        bg.0 = if selected { fill } else if *interaction == Interaction::Hovered { SURFACE_HOVER } else { SURFACE };
        border.0 = if selected { accent } else { BORDER };
        let underline = Val::Px(if selected { 4.0 } else { 1.0 });
        if node.border.bottom != underline { node.border.bottom = underline; }
    }
    for (mut text, mut color) in &mut description {
        if color.0 != accent { color.0 = accent; }
        if text.as_str() != data.mode.description() {
            **text = data.mode.description().into();
        }
    }
}

/// 押下は高さのあるボタンで判定し、音量は内側の目盛りに対する横位置から求める。
fn title_volume_slider(
    sliders: Query<&Interaction, With<VolumeSlider>>,
    tracks: Query<(&Parent, &RelativeCursorPosition)>,
    config: Res<AudioConfig>,
    mut ev_vol: EventWriter<SetSfxVolume>,
) {
    for (parent, cursor) in &tracks {
        if !matches!(sliders.get(parent.get()), Ok(Interaction::Pressed)) {
            continue;
        }
        if let Some(pos) = cursor.normalized {
            let volume = pos.x.clamp(0.0, 1.0);
            if (volume - config.volume).abs() >= 0.005 {
                ev_vol.send(SetSfxVolume(volume));
            }
        }
    }
}

/// AudioConfig が変わったらスライダーと表示を更新。
fn update_volume_slider_display(
    config: Res<AudioConfig>,
    mut display_q: Query<&mut Text, With<VolumeDisplay>>,
    mut fill_q: Query<&mut Node, With<VolumeSliderFill>>,
) {
    if config.is_changed() {
        for mut t in &mut display_q {
            **t = format!("{:.0}%", config.volume * 100.0);
        }

        for mut node in &mut fill_q {
            node.width = Val::Percent(config.volume * 100.0);
        }
    }
}

/// 音量スライダーのホバー/プレス色。
fn volume_slider_visual(
    mut slider_q: Query<
        (&Interaction, &mut BackgroundColor),
        (Changed<Interaction>, With<VolumeRow>),
    >,
) {
    for (i, mut bg) in &mut slider_q {
        bg.0 = match i {
            Interaction::Pressed  => VOL_SLIDER_PRESS,
            Interaction::Hovered  => VOL_SLIDER_HOVER,
            Interaction::None     => SURFACE,
        };
    }
}

// ── Game setup / cleanup ─────────────────────────────────────────────────────

fn setup_game(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut combo_fx: ResMut<ComboDisplayFx>,
    font: Res<DisplayFont>,
    data: Res<GameData>,
) {
    combo_fx.last_combo = 0;
    combo_fx.pulse_timer = 0.0;
    combo_fx.break_timer = 0.0;
    combo_fx.broken_from = 0;

    for (thickness, color, depth) in [
        (14.0, Color::srgba(0.25, 0.28, 1.0, 0.14), -2.0),
        (8.0, TARGET_GLOW, -1.0),
        (TARGET_THICKNESS, TARGET_COLOR, 0.0),
    ] {
        commands.spawn((
            Mesh2d(meshes.add(target_dash_mesh(thickness))),
            MeshMaterial2d(materials.add(color)),
            Transform::from_xyz(0.0, 0.0, depth),
            TargetRing,
        ));
    }

    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(16.0)),
                position_type: PositionType::Absolute,
                ..default()
            },
            HudRoot,
        ))
        .with_children(|p| {
            p.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    position_type: PositionType::Absolute,
                    ..default()
                },
                BackgroundColor(Color::srgba(1.0, 0.2, 0.2, 0.0)),
                ZIndex(1),
                MissFlashOverlay,
            ));
            if data.mode == GameMode::Survival {
                spawn_lives(p, &font);
            } else {
                p.spawn((
                    Text::new(data.mode.label()), font.at(LABEL_SIZE), TextColor(VIOLET),
                    BackgroundColor(BG_COLOR),
                    Node { position_type: PositionType::Absolute, bottom: Val::Px(SPACE_MD), ..default() },
                    ModeText,
                ));
            }
            p.spawn((
                Text::new(if data.mode == GameMode::Survival { "SURVIVED" } else { "TIME LEFT" }),
                font.at(LABEL_SIZE),
                TextColor(MUTED),
                BackgroundColor(BG_COLOR),
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(SPACE_MD),
                    right: Val::Px(SPACE_LG),
                    ..default()
                },
            ));
            p.spawn((
                Text::new(""),
                font.at(40.0),
                TextColor(ACCENT),
                BackgroundColor(BG_COLOR),
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(32.0),
                    right: Val::Px(SPACE_LG),
                    ..default()
                },
                TimerText,
            ));
            p.spawn((
                Text::new("SCORE"),
                font.at(LABEL_SIZE),
                TextColor(MUTED),
                BackgroundColor(BG_COLOR),
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(SPACE_MD),
                    left: Val::Px(SPACE_LG),
                    ..default()
                },
            ));
            p.spawn((
                Text::new("0"),
                font.at(40.0),
                TextColor(INK),
                BackgroundColor(BG_COLOR),
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(32.0),
                    left: Val::Px(SPACE_LG),
                    ..default()
                },
                ScoreText,
            ));
            p.spawn((
                Text::new(""),
                font.at(32.0),
                TextColor(Color::srgba(0.8, 0.9, 1.0, 0.0)),
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(80.0),
                    left: Val::Px(SPACE_LG),
                    ..default()
                },
                TextLayout::new_with_justify(JustifyText::Center),
                ComboText,
            ));
            p.spawn((
                Text::new(""),
                font.at(LABEL_SIZE),
                TextColor(Color::srgba(0.7, 0.82, 1.0, 0.0)),
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(80.0),
                    right: Val::Px(SPACE_LG),
                    ..default()
                },
                TextLayout::new_with_justify(JustifyText::Center),
                ComboSubText,
            ));
        });
}

// ライフは点灯数と文字の両方で示す。判定文字の移動範囲を避けて画面下に固定する。
fn spawn_lives(parent: &mut ChildBuilder, font: &DisplayFont) {
    parent.spawn((
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(SPACE_SM),
            padding: UiRect::axes(Val::Px(SPACE_MD), Val::Px(4.0)),
            column_gap: Val::Px(SPACE_MD),
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(SURFACE),
        BorderRadius::MAX,
    )).with_children(|row| {
        row.spawn((Text::new(GameMode::Survival.label()), font.at(LABEL_SIZE), TextColor(INK)));
        row.spawn(Node { column_gap: Val::Px(4.0), ..default() }).with_children(|meter| {
            for index in 0..INITIAL_LIVES {
                meter.spawn((
                    Node { width: Val::Px(20.0), height: Val::Px(SPACE_SM), ..default() },
                    BackgroundColor(CORAL),
                    BorderRadius::MAX,
                    glow(CORAL_GLOW, SPACE_SM),
                    LifeSegment(index),
                ));
            }
        });
        row.spawn((Text::new(""), font.at(LABEL_SIZE), TextColor(CORAL), ModeText));
    });
}

fn update_mode_text(
    data: Res<GameData>,
    mut text: Query<&mut Text, With<ModeText>>,
    mut segments: Query<(&LifeSegment, &mut BackgroundColor, &mut BoxShadow)>,
) {
    let label = match data.mode {
        GameMode::Rhythm => RhythmChart::section(data.elapsed),
        GameMode::Classic => data.mode.label(),
        GameMode::Survival => {
            for (segment, mut fill, mut shadow) in &mut segments {
                let active = segment.0 < data.lives;
                let color = if active { CORAL } else { BORDER };
                if fill.0 != color {
                    fill.0 = color;
                    shadow.color = if active { CORAL_GLOW } else { Color::NONE };
                }
            }
            for mut t in &mut text {
                let lives = if data.lives == 1 { "LIFE" } else { "LIVES" };
                let label = format!("{} {lives}", data.lives);
                if t.as_str() != label { **t = label; }
            }
            return;
        }
    };
    for mut t in &mut text {
        if t.as_str() != label { **t = label.into(); }
    }
}

fn cleanup_game(
    mut commands: Commands,
    pulses:    Query<Entity, With<Pulse>>,
    rings:     Query<Entity, With<TargetRing>>,
    judgments: Query<Entity, With<JudgmentText>>,
    hud:       Query<Entity, With<HudRoot>>,
) {
    for e in pulses.iter().chain(rings.iter()).chain(judgments.iter()) {
        commands.entity(e).despawn_recursive();
    }
    for e in &hud {
        commands.entity(e).despawn_recursive();
    }
}

// ── Game systems ─────────────────────────────────────────────────────────────

fn tick_timer(time: Res<Time>, mut data: ResMut<GameData>) {
    data.tick(time.delta_secs());
}

fn spawn_pulses(
    time: Res<Time>,
    mut data: ResMut<GameData>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    if data.finished { return; }
    if data.mode == GameMode::Rhythm {
        let elapsed = data.elapsed;
        let travel = (PULSE_START_RADIUS - TARGET_RADIUS) / PULSE_SPEED;
        while let Some(hit_at) = data.rhythm.next_due(elapsed, travel) {
            let radius = TARGET_RADIUS + (hit_at - elapsed) * PULSE_SPEED;
            commands.spawn((
                Mesh2d(meshes.add(annulus_mesh(radius.max(0.0), 3.5))),
                MeshMaterial2d(materials.add(PULSE_COLOR)),
                Transform::from_xyz(0.0, 0.0, 1.0),
                Pulse { radius, missed: false, hit_at: Some(hit_at), speed: PULSE_SPEED },
            ));
        }
    } else {
        data.pulse_timer -= time.delta_secs();
        if data.pulse_timer <= 0.0 {
            let speed = data.pulse_speed();
            let interval = data.pulse_interval();
            let hit_at = if data.mode == GameMode::Survival {
                // 出現予定からの遅れを次の間隔と現在の位置に反映し、拍がずれるのを防ぐ。
                let spawn_at = data.elapsed + data.pulse_timer;
                data.pulse_timer += interval;
                Some(spawn_at + (PULSE_START_RADIUS - TARGET_RADIUS) / speed)
            } else {
                data.pulse_timer = interval;
                None
            };
            commands.spawn((
                Mesh2d(meshes.add(annulus_mesh(PULSE_START_RADIUS, 3.5))),
                MeshMaterial2d(materials.add(PULSE_COLOR)),
                Transform::from_xyz(0.0, 0.0, 1.0),
                Pulse { radius: PULSE_START_RADIUS, missed: false, hit_at, speed },
            ));
        }
    }
}

fn move_pulses(
    time: Res<Time>,
    data: Res<GameData>,
    mut pulses: Query<(&mut Pulse, &Mesh2d)>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let dt = time.delta_secs();
    for (mut pulse, mesh2d) in &mut pulses {
        pulse.radius = match pulse.hit_at {
            Some(hit_at) => TARGET_RADIUS + (hit_at - data.elapsed) * pulse.speed,
            None => pulse.radius - pulse.speed * dt,
        };
        if let Some(mesh) = meshes.get_mut(mesh2d.0.id()) {
            *mesh = annulus_mesh(pulse.radius.max(0.0), 3.5);
        }
    }
}

fn judge_pulses(
    mouse: Res<ButtonInput<MouseButton>>,
    touch: Res<Touches>,
    keys:  Res<ButtonInput<KeyCode>>,
    mut pulses: Query<(Entity, &mut Pulse)>,
    mut data:   ResMut<GameData>,
    mut commands: Commands,
    mut ev_sfx: EventWriter<PlaySoundEffect>,
) {
    // tick_timer が最高点を確定した後は、次の画面に切り替わるまで判定しない。
    if data.finished { return; }
    let pressed = mouse.just_pressed(MouseButton::Left)
        || touch.any_just_pressed()
        || keys.just_pressed(KeyCode::Space);

    // 1フレームで前の音を見送り、次の音に届く場合がある。先に全ての見送りを
    // 確定してから最も近い1音に入力を適用し、古いコンボ倍率の持ち越しを防ぐ。
    let mut missed = false;
    let mut best: Option<(Entity, f32)> = None;
    for (entity, mut pulse) in &mut pulses {
        if pulse.radius < TARGET_RADIUS - GOOD_WINDOW {
            if !pulse.missed {
                pulse.missed = true;
                missed = true;
                data.apply(Judgment::Miss);
                ev_sfx.send(PlaySoundEffect(SoundEffect::Miss));
                if data.finished { return; }
            }
            if pulse.radius < TARGET_RADIUS - GOOD_WINDOW - 4.0 {
                commands.entity(entity).despawn_recursive();
            }
            continue;
        }
        if !pressed { continue; }
        let dist = (pulse.radius - TARGET_RADIUS).abs();
        if dist <= GOOD_WINDOW && best.is_none_or(|(_, d)| dist < d) {
            best = Some((entity, dist));
        }
    }

    let judgment = if let Some((entity, dist)) = best {
        commands.entity(entity).despawn_recursive();
        data.judge(dist)
    } else if pressed || missed {
        Judgment::Miss
    } else {
        return;
    };
    // 見逃したフレームでの遅いタップは、同じミスでライフを二重に減らさない。
    if judgment != Judgment::Miss || !missed {
        data.apply(judgment);
    }

    let color = match judgment {
        Judgment::Perfect => PERFECT_COLOR,
        Judgment::Good => GOOD_COLOR,
        Judgment::Miss => MISS_COLOR,
    };

    if judgment != Judgment::Miss {
        if judgment == Judgment::Perfect {
            ev_sfx.send(PlaySoundEffect(SoundEffect::HitPerfect { combo: data.combo }));
        } else {
            ev_sfx.send(PlaySoundEffect(SoundEffect::HitGood { combo: data.combo }));
        }

        if data.combo % COMBO_MILESTONE == 0 {
            ev_sfx.send(PlaySoundEffect(SoundEffect::Combo { combo: data.combo }));
        }
    } else if !missed {
        // 見送りと遅い入力が同じフレームなら、ミス音はすでに再生済み。
        ev_sfx.send(PlaySoundEffect(SoundEffect::Miss));
    }

    spawn_judgment_text(&mut commands, judgment.label(), color);
}

#[cfg(test)]
mod judgment_tests {
    use super::*;

    // 描画や音声デバイスを使わず、本番の時計・譜面・移動・採点を順番に動かす。
    fn game(mode: GameMode) -> App {
        let mut app = App::new();
        let mut data = GameData(Round::default());
        data.mode = mode;
        data.reset();
        app.insert_resource(data)
            .init_resource::<Time>()
            .init_resource::<NextState<AppState>>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<ColorMaterial>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Touches>()
            .add_event::<PlaySoundEffect>()
            .add_systems(Update, (tick_timer, spawn_pulses, move_pulses, judge_pulses, finish_round, update_judgment_texts).chain());
        app
    }

    fn step(app: &mut App, millis: u64, tap: bool) -> Vec<SoundEffect> {
        let world = app.world_mut();
        world.resource_mut::<Time>().advance_by(std::time::Duration::from_millis(millis));
        let mut keys = world.resource_mut::<ButtonInput<KeyCode>>();
        keys.reset_all();
        if tap { keys.press(KeyCode::Space); }
        app.update();
        let world = app.world_mut();
        assert!(world.query::<&JudgmentText>().iter(world).count() <= 1);
        world.resource_mut::<Events<PlaySoundEffect>>().drain().map(|event| event.0).collect()
    }

    #[test]
    fn slow_frames_still_break_the_combo_and_judge_every_note_once() {
        // 20fpsで冒頭の1音だけを打つ。2音目は半径38から27まで1フレームで進む。
        let mut app = game(GameMode::Rhythm);
        let mut misses = 0;
        for frame in 1..=600 {
            misses += step(&mut app, 50, frame == 24).iter()
                .filter(|sfx| matches!(sfx, SoundEffect::Miss)).count();
            if frame == 24 { assert_eq!(app.world().resource::<GameData>().combo, 1); }
            if frame == 43 { assert_eq!(app.world().resource::<GameData>().combo, 0); }
        }
        assert_eq!(app.world().resource::<GameData>().score, 100);
        assert_eq!(misses, 43);
    }

    #[test]
    fn skipped_beat_breaks_combo_before_the_next_hit() {
        let mut app = game(GameMode::Rhythm);
        // 6.8、7.6、8.4、9.2秒で成功。10.10秒から10.30秒へ飛ぶ。
        for frame in 1..=202 {
            step(&mut app, 50, matches!(frame, 136 | 152 | 168 | 184));
        }
        assert_eq!(app.world().resource::<GameData>().combo, 4);
        let sounds = step(&mut app, 200, true);
        let data = app.world().resource::<GameData>();
        assert_eq!((data.score, data.combo, data.best_combo), (450, 1, 4));
        assert!(matches!(sounds.as_slice(), [SoundEffect::Miss, SoundEffect::HitGood { combo: 1 }]));
    }

    #[test]
    fn late_tap_only_misses_once_and_expired_round_is_silent() {
        let mut app = game(GameMode::Rhythm);
        for _ in 0..26 { step(&mut app, 50, false); }
        assert!(matches!(step(&mut app, 50, true).as_slice(), [SoundEffect::Miss]));
        for _ in 27..599 { step(&mut app, 50, false); }
        assert!(step(&mut app, 100, true).is_empty());
        let data = app.world().resource::<GameData>();
        assert_eq!(data.time_left, 0.0);
        assert_eq!(data.score, data.high_score());
    }

    #[test]
    fn survival_does_not_double_charge_a_late_tap_or_score_after_the_last_life() {
        let mut app = game(GameMode::Survival);
        // 1音目が判定範囲を出た瞬間に入力し、2音目を打つ。以降は2音見送る。
        for frame in 1..=93 {
            let sounds = step(&mut app, 50, matches!(frame, 21 | 42));
            if frame == 21 {
                assert!(matches!(sounds.as_slice(), [SoundEffect::Miss]));
                assert_eq!(app.world().resource::<GameData>().lives, 2);
            }
            if frame == 92 {
                assert_eq!(app.world().resource::<GameData>().lives, 1);
            }
        }
        assert!(matches!(
            app.world().resource::<NextState<AppState>>(),
            NextState::Pending(AppState::GameOver)
        ));
        assert!(step(&mut app, 50, true).is_empty());
        let data = app.world().resource::<GameData>();
        assert_eq!((data.lives, data.score, data.high_score()), (0, 100, 100));
    }

    #[test]
    fn three_early_taps_end_survival_before_the_first_hit() {
        let mut app = game(GameMode::Survival);
        for lives in [2, 1, 0] {
            assert!(matches!(step(&mut app, 100, true).as_slice(), [SoundEffect::Miss]));
            let data = app.world().resource::<GameData>();
            assert_eq!(data.lives, lives);
            assert_eq!(data.finished, lives == 0);
        }
    }

    #[test]
    fn survival_keeps_in_flight_speed_and_continues_past_thirty_seconds() {
        let mut app = game(GameMode::Survival);
        // 9.6秒に出たリングは10秒をまたいでも初速で届く。以後は加速後の拍で押す。
        let taps = [
            910, 2110, 3310, 4510, 5710, 6910, 8110, 9310, 10510, 11630, 12750, 13870,
            14990, 16110, 17230, 18350, 19470, 20590, 21640, 22680, 23720, 24760, 25800,
            26840, 27880, 28920, 29960, 31000,
        ];
        for millis in (10..=31000).step_by(10) {
            step(&mut app, 10, taps.contains(&millis));
        }
        let data = app.world().resource::<GameData>();
        assert_eq!((data.lives, data.combo), (3, taps.len() as u32));
        assert!(data.elapsed > 30.0 && !data.finished);
    }

    #[test]
    fn long_survival_hud_keeps_full_numbers_in_compact_sizes() {
        let mut app = game(GameMode::Survival);
        app.init_resource::<ComboDisplayFx>()
            .add_systems(Update, (update_hud, animate_combo_display).chain().after(finish_round));
        let world = app.world_mut();
        let score = world.spawn((Text::default(), ScoreText)).id();
        let timer = world.spawn((Text::default(), TimerText)).id();
        let combo = world.spawn((Text::default(), ComboText)).id();
        let mut data = world.resource_mut::<GameData>();
        data.score = 1_000_000;
        data.elapsed = 1_234.0;
        data.combo = 200;
        app.update();
        let world = app.world();
        for (entity, label, upper_bound) in [
            (score, "1000000", 27.0),
            (timer, "1234.0", 32.0),
            (combo, "200 COMBO", 34.0),
        ] {
            assert_eq!(world.get::<Text>(entity).unwrap().as_str(), label);
            assert!(world.get::<TextFont>(entity).unwrap().font_size <= upper_bound);
        }
    }

    #[test]
    fn only_survival_shares_elapsed_time() {
        for mode in [GameMode::Classic, GameMode::Rhythm, GameMode::Survival] {
            let mut round = Round::default();
            round.mode = mode;
            round.reset();
            round.tick(1.25);
            round.apply(Judgment::Good);
            let text = share_text(&round);
            assert!(text.contains(mode.label()) && text.contains("Score: 50 / Max Combo: 1"));
            assert_eq!(text.contains("Survived 1.2s"), mode == GameMode::Survival);
        }
    }

    #[test]
    fn classic_cannot_score_on_the_expiry_frame() {
        let mut app = game(GameMode::Classic);
        // 16ms刻みでは時間切れのフレームに最後のリングがGOODの範囲に入る。
        for _ in 1..1875 { step(&mut app, 16, false); }
        assert!(app.world().resource::<GameData>().time_left > 0.0);
        assert!(step(&mut app, 16, true).is_empty());
        let world = app.world_mut();
        assert!(world.query::<&Pulse>().iter(world)
            .any(|pulse| (pulse.radius - TARGET_RADIUS).abs() <= GOOD_WINDOW));
        let data = world.resource::<GameData>();
        assert_eq!(data.time_left, 0.0);
        assert_eq!((data.score, data.high_score()), (0, 0));
    }
}

fn finish_round(data: Res<GameData>, mut next: ResMut<NextState<AppState>>) {
    if data.finished { next.set(AppState::GameOver); }
}

fn animate_combo_display(
    time: Res<Time>,
    data: Res<GameData>,
    mut combo_fx: ResMut<ComboDisplayFx>,
    mut combo_q: Query<
        (&mut TextFont, &mut TextColor),
        (With<ComboText>, Without<ComboSubText>),
    >,
    mut combo_sub_q: Query<
        (&mut TextFont, &mut TextColor),
        (With<ComboSubText>, Without<ComboText>),
    >,
    mut miss_flash_q: Query<&mut BackgroundColor, With<MissFlashOverlay>>,
) {
    if combo_fx.last_combo != data.combo {
        if data.combo > combo_fx.last_combo {
            combo_fx.pulse_timer = COMBO_PULSE_DURATION;
        } else if data.combo < combo_fx.last_combo {
            combo_fx.pulse_timer = 0.0;
            if combo_fx.last_combo >= 2 {
                combo_fx.break_timer = COMBO_BREAK_DURATION;
                combo_fx.broken_from = combo_fx.last_combo;
            }
        }
        combo_fx.last_combo = data.combo;
    }

    combo_fx.pulse_timer = (combo_fx.pulse_timer - time.delta_secs()).max(0.0);
    combo_fx.break_timer = (combo_fx.break_timer - time.delta_secs()).max(0.0);
    let pulse = if COMBO_PULSE_DURATION > 0.0 {
        combo_fx.pulse_timer / COMBO_PULSE_DURATION
    } else {
        0.0
    };
    let break_pulse = if COMBO_BREAK_DURATION > 0.0 {
        combo_fx.break_timer / COMBO_BREAK_DURATION
    } else {
        0.0
    };
    let combo_visible = data.combo >= 2;
    let combo_stage = if data.combo >= 20 {
        2
    } else if data.combo >= 10 {
        1
    } else {
        0
    };
    let (base_font_size, base_color, sub_color) = match combo_stage {
        2 => (
            40.0,
            Color::srgba(1.0, 0.93, 0.38, 0.96),
            Color::srgba(1.0, 0.84, 0.30, 0.88),
        ),
        1 => (
            36.0,
            Color::srgba(0.88, 0.94, 1.0, 0.92),
            Color::srgba(0.62, 0.84, 1.0, 0.82),
        ),
        _ => (
            32.0,
            Color::srgba(0.78, 0.90, 1.0, 0.82),
            Color::srgba(0.74, 0.84, 1.0, 0.76),
        ),
    };
    let pulse_boost = match combo_stage {
        2 => 8.0,
        1 => 6.0,
        _ => 4.0,
    };
    let alpha = if combo_visible { base_color.to_srgba().alpha + pulse * 0.08 } else { 0.0 };
    // 320px幅でも右の倍率や途切れたコンボ数を隠さず、字形のサイズ数も抑える。
    let combo_limit = match data.combo {
        0..=99 => 42.0,
        100..=999 => 34.0,
        1_000..=99_999 => 28.0,
        _ => 20.0,
    };
    let font_size = (base_font_size + pulse * pulse_boost).round().min(combo_limit);
    let sub_font_size = (16.0 + combo_stage as f32 * 2.0 + pulse * 4.0).round();
    let break_visible = combo_fx.break_timer > 0.0;

    for (mut font, mut color) in &mut combo_q {
        if break_visible {
            font.font_size = if combo_fx.broken_from < 1_000 { 24.0 } else { BODY_SIZE };
            color.0 = Color::srgba(1.0, 0.34 + break_pulse * 0.20, 0.34 + break_pulse * 0.10, 0.78 * break_pulse);
        } else if combo_visible {
            font.font_size = font_size;
            let c = base_color.to_srgba();
            color.0 = Color::srgba(c.red, c.green, c.blue, alpha);
        } else {
            font.font_size = base_font_size;
            color.0 = Color::srgba(0.8, 0.9, 1.0, 0.0);
        }
    }

    for (mut font, mut color) in &mut combo_sub_q {
        if break_visible {
            font.font_size = LABEL_SIZE;
            color.0 = Color::srgba(1.0, 0.72, 0.72, 0.68 * break_pulse);
        } else if combo_visible {
            font.font_size = sub_font_size;
            let c = sub_color.to_srgba();
            color.0 = Color::srgba(c.red, c.green, c.blue, (c.alpha + pulse * 0.06).clamp(0.0, 1.0));
        } else {
            font.font_size = 20.0;
            color.0 = Color::srgba(0.7, 0.82, 1.0, 0.0);
        }
    }

    for mut flash in &mut miss_flash_q {
        flash.0 = if break_visible {
            Color::srgba(1.0, 0.10, 0.12, 0.16 * break_pulse)
        } else {
            Color::srgba(1.0, 0.2, 0.2, 0.0)
        };
    }
}

// 320px幅で左右の余白を除いた272pxを、得点と秒数で分ける。
// 長時間のプレイでも数字を省略せず、連続的な文字サイズ変更も避ける。
fn hud_number_size(chars: usize) -> f32 {
    match chars {
        0..=5 => 40.0,
        6 => 32.0,
        7 => 27.0,
        8 => 24.0,
        _ => BODY_SIZE,
    }
}

fn update_hud(
    data: Res<GameData>,
    mut score_q: Query<(&mut Text, &mut TextFont), (With<ScoreText>, Without<ComboText>, Without<TimerText>)>,
    mut combo_q: Query<&mut Text, (With<ComboText>, Without<ScoreText>, Without<TimerText>, Without<ComboSubText>)>,
    mut combo_sub_q: Query<&mut Text, (With<ComboSubText>, Without<ComboText>, Without<ScoreText>, Without<TimerText>)>,
    mut timer_q: Query<(&mut Text, &mut TextFont), (With<TimerText>, Without<ScoreText>, Without<ComboText>)>,
    combo_fx: Res<ComboDisplayFx>,
) {
    for (mut t, mut font) in &mut score_q {
        let value = data.score.to_string();
        if t.as_str() != value {
            font.font_size = hud_number_size(value.len());
            **t = value;
        }
    }
    for mut t in &mut combo_q {
        if data.combo >= 2 {
            **t = format!("{} COMBO", data.combo);
        } else if combo_fx.break_timer > 0.0 {
            **t = "COMBO BREAK".to_string();
        } else {
            **t = String::new();
        }
    }
    for mut t in &mut combo_sub_q {
        if data.combo >= 2 {
            **t = format!("x{}", data.combo_multiplier());
        } else if combo_fx.break_timer > 0.0 {
            let count = combo_fx.broken_from;
            **t = if count < 1_000_000 { format!("lost at {count}") } else { format!("lost {count}") };
        } else {
            **t = String::new();
        }
    }
    let seconds = if data.mode == GameMode::Survival { data.elapsed } else { data.time_left };
    for (mut t, mut font) in &mut timer_q {
        let value = format!("{seconds:.1}");
        if t.as_str() != value {
            font.font_size = hud_number_size(value.len());
            **t = value;
        }
    }
}

fn update_judgment_texts(
    time: Res<Time>,
    mut commands: Commands,
    mut q: Query<(Entity, &mut JudgmentText, &mut Transform, &mut TextColor, &Text2d)>,
) {
    // 連打の間隔は判定表示の寿命より短い。直近の判定だけを残して重なりを防ぐ。
    let latest = q.iter()
        .max_by(|a, b| a.1.timer.total_cmp(&b.1.timer))
        .map(|item| item.0);
    for (entity, mut jt, mut transform, mut color, text) in &mut q {
        if Some(entity) != latest {
            commands.entity(entity).despawn_recursive();
            continue;
        }
        let is_perfect = text.0 == "PERFECT";
        let rise_speed = if is_perfect { 82.0 } else { 60.0 };
        let growth = if is_perfect { 1.0 / 6.0 } else { 0.1 };

        jt.timer -= time.delta_secs();
        transform.translation.y += rise_speed * time.delta_secs();
        let alpha = (jt.timer / 0.8).clamp(0.0, 1.0);
        transform.scale = Vec3::splat(1.0 + alpha * growth);
        let c = color.0.to_srgba();
        color.0 = Color::srgba(c.red, c.green, c.blue, alpha);
        if jt.timer <= 0.0 { commands.entity(entity).despawn_recursive(); }
    }
}

// ── Game Over ────────────────────────────────────────────────────────────────

fn setup_game_over(mut commands: Commands, data: Res<GameData>, font: Res<DisplayFont>) {
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceEvenly,
                row_gap: Val::Vh(1.0),
                ..default()
            },
            GameOverScreen,
        ))
        .with_children(|p| {
            let survival = data.mode == GameMode::Survival;
            let (headline, accent) = if survival {
                (format!("{}  /  {:.1}s", data.mode.label(), data.elapsed), CORAL)
            } else {
                (format!("{} / COMPLETE", data.mode.label()), VIOLET)
            };
            p.spawn((Text::new(headline), font.at(20.0), TextColor(accent)));
            // 長時間のサバイバルでも得点の桁を省略せず、リングの内側に収める。
            let score_size = match data.score {
                0..=999 => DISPLAY_SIZE,
                1000..=9999 => 48.0,
                10000..=99999 => 40.0,
                100000..=999999 => 32.0,
                1000000..=99999999 => 24.0,
                _ => BODY_SIZE,
            };
            p.spawn((
                Node {
                    height: Val::Vh(28.0),
                    min_width: Val::Px(156.0),
                    min_height: Val::Px(80.0),
                    max_height: Val::Px(208.0),
                    aspect_ratio: Some(1.0),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(BG_COLOR),
                BorderColor(if survival { CORAL } else { ACCENT }),
                BorderRadius::MAX,
                glow(if survival { CORAL_GLOW } else { CYAN_GLOW }, SPACE_MD),
            ))
            .with_children(|ring| {
                ring.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        width: Val::Percent(90.0),
                        height: Val::Percent(90.0),
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    BorderColor(BORDER),
                    BorderRadius::MAX,
                ));
                ring.spawn((Text::new(data.score.to_string()), font.at(score_size), TextColor(INK)));
            });

            p.spawn(Node {
                width: Val::Percent(82.0),
                max_width: Val::Px(340.0),
                ..default()
            })
            .with_children(|row| {
                for (label, value) in [("Best combo", data.best_combo), ("High score", data.high_score())] {
                    row.spawn(Node {
                        width: Val::Percent(50.0),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|stat| {
                        stat.spawn((Text::new(label), font.at(LABEL_SIZE), TextColor(MUTED)));
                        let size = if value < 10_000_000 { 28.0 } else { BODY_SIZE };
                        stat.spawn((Text::new(value.to_string()), font.at(size), TextColor(INK)));
                    });
                }
            });

            p.spawn(Node {
                width: Val::Percent(88.0),
                max_width: Val::Px(340.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(SPACE_SM),
                margin: UiRect::top(Val::Px(SPACE_SM)),
                ..default()
            })
            .with_children(|row| {
                spawn_button(row, "RETRY", &font, ButtonStyle::Primary, RetryButton);
                row.spawn(Node {
                    width: Val::Percent(100.0),
                    column_gap: Val::Px(SPACE_SM),
                    ..default()
                }).with_children(|actions| {
                    spawn_button(actions, "CHANGE MODE", &font, ButtonStyle::Secondary, MenuButton);
                    #[cfg(target_arch = "wasm32")]
                    spawn_button(actions, "SHARE ON X", &font, ButtonStyle::Secondary, ShareButton);
                });
            });

            p.spawn((
                Text::new("Space / Enter to retry"),
                font.at(LABEL_SIZE),
                TextColor(MUTED),
            ));
        });
}

fn game_over_input(
    keys:    Res<ButtonInput<KeyCode>>,
    retry_q: Query<&Interaction, (Changed<Interaction>, With<RetryButton>)>,
    menu_q: Query<&Interaction, (Changed<Interaction>, With<MenuButton>)>,
    mut next: ResMut<NextState<AppState>>,
    mut data: ResMut<GameData>,
    mut ev_sfx: EventWriter<PlaySoundEffect>,
) {
    if keys.just_pressed(KeyCode::Escape) || menu_q.iter().any(|i| *i == Interaction::Pressed) {
        next.set(AppState::Title);
        return;
    }
    let retry = keys.just_pressed(KeyCode::Space)
        || keys.just_pressed(KeyCode::Enter)
        || retry_q.iter().any(|i| *i == Interaction::Pressed);

    if retry {
        ev_sfx.send(PlaySoundEffect(SoundEffect::UiClick));
        data.reset();
        next.set(AppState::Playing);
    }
}

fn primary_button_visual<M: Component>(
    mut q: Query<(&Interaction, &mut BackgroundColor), (Changed<Interaction>, With<M>)>,
) {
    for (i, mut bg) in &mut q {
        bg.0 = match i {
            Interaction::Pressed => PRIMARY_PRESS,
            Interaction::Hovered => PRIMARY_HOVER,
            Interaction::None    => ACCENT,
        };
    }
}

fn secondary_button_visual<M: Component>(
    mut q: Query<(&Interaction, &mut BackgroundColor), (Changed<Interaction>, With<M>)>,
) {
    for (interaction, mut bg) in &mut q {
        bg.0 = match interaction {
            Interaction::Pressed => BG_COLOR,
            Interaction::Hovered => SURFACE_HOVER,
            Interaction::None => SURFACE,
        };
    }
}

#[cfg(target_arch = "wasm32")]
fn share_button_system(
    q: Query<&Interaction, (Changed<Interaction>, With<ShareButton>)>,
    data: Res<GameData>,
) {
    if q.iter().any(|i| *i == Interaction::Pressed) {
        open_tweet(&data);
    }
}

// ── X (Twitter) share ─────────────────────────────────────────────────────────

#[cfg(any(target_arch = "wasm32", test))]
fn share_text(data: &Round) -> String {
    let survival = if data.mode == GameMode::Survival {
        format!(" / Survived {:.1}s", data.elapsed)
    } else {
        String::new()
    };
    format!(
        "🎵 PULSE ({}) - Score: {} / Max Combo: {}{survival}\nシンプルなリズムゲームに挑戦！\n{GAME_URL}\n#PULSE #ゲーム制作 #bevy",
        data.mode.label(), data.score, data.best_combo
    )
}

#[cfg(target_arch = "wasm32")]
fn open_tweet(data: &Round) {
    let url = format!(
        "https://twitter.com/intent/tweet?text={}",
        percent_encode(&share_text(data))
    );
    if let Some(window) = web_sys::window() {
        let _ = window.open_with_url_and_target_and_features(&url, "_blank", "noopener,noreferrer");
    }
}

#[cfg(target_arch = "wasm32")]
fn percent_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 3);
    for byte in s.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char);
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}
