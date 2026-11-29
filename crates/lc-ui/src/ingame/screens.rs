//! Visual-only Minecraft Java Edition menu screens.

use egui::{Color32, Image, Painter, Rect, Sense, Ui, pos2, vec2};

use super::{
    panorama::Panorama,
    state::{LANGUAGES, MenuState, Screen},
    widgets::{self, Visuals},
};

const TEXT: Color32 = Color32::from_rgb(255, 255, 255);
const DIM: Color32 = Color32::from_rgb(170, 170, 170);
const GOLD: Color32 = Color32::from_rgb(255, 220, 90);

type OptionRow = (
    &'static str,
    &'static str,
    Option<Screen>,
    Option<Screen>,
    bool,
);
type SkinRow = (&'static str, &'static str, fn(&mut MenuState));

/// Dispatch one frame to the current screen.
pub fn show(
    ui: &mut Ui,
    rect: Rect,
    state: &mut MenuState,
    visuals: &Visuals,
    panorama: &mut Panorama,
) {
    match state.screen {
        Screen::Loading => loading(ui.painter(), rect, state, visuals),
        Screen::MainMenu => main_menu(ui, rect, state, visuals, panorama),
        Screen::Singleplayer => create_world(ui, rect, state, visuals, panorama),
        Screen::Multiplayer => multiplayer(ui, rect, state, visuals, panorama),
        Screen::CreateWorld => create_world(ui, rect, state, visuals, panorama),
        Screen::WorldSettings => world_settings(ui, rect, state, visuals, panorama),
        Screen::Options => options(ui, rect, state, visuals, panorama),
        Screen::Video => video(ui, rect, state, visuals, panorama),
        Screen::Controls => controls(ui, rect, state, visuals, panorama),
        Screen::SkinCustomization => skin_customization(ui, rect, state, visuals, panorama),
        Screen::OnlineOptions => online_options(ui, rect, state, visuals, panorama),
        Screen::Credits => credits(ui, rect, state, visuals, panorama),
        Screen::Language => language(ui, rect, state, visuals, panorama),
        Screen::Accessibility => accessibility(ui, rect, state, visuals, panorama),
        Screen::Pause => pause(ui, rect, state, visuals),
    }
    transition(ui.painter(), rect, state);
}

fn backdrop(
    painter: &Painter,
    rect: Rect,
    visuals: &Visuals,
    _panorama: &mut Panorama,
    _yaw: f32,
    _pitch: f32,
) {
    widgets::fill(
        painter,
        &visuals.textures.still_panorama,
        rect,
        Color32::WHITE,
    );
    painter.image(
        visuals.textures.overlay.id(),
        rect,
        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
        Color32::WHITE,
    );
    painter.rect_filled(
        rect,
        egui::CornerRadius::ZERO,
        Color32::from_rgba_premultiplied(0, 0, 0, 24),
    );
}

fn transition(painter: &Painter, rect: Rect, state: &MenuState) {
    if state.transition >= 1.0 {
        return;
    }
    let alpha = ((1.0 - state.transition) * 255.0).clamp(0.0, 255.0) as u8;
    painter.rect_filled(
        rect,
        egui::CornerRadius::ZERO,
        Color32::from_black_alpha(alpha),
    );
}

fn centered(rect: Rect, width: f32, height: f32, y_offset: f32) -> Rect {
    Rect::from_center_size(
        pos2(rect.center().x, rect.min.y + y_offset),
        vec2(width, height),
    )
}

fn column(rect: Rect, width: f32, height: f32, gap: f32, top: f32) -> Vec<Rect> {
    let mut y = top;
    (0..5)
        .map(|_| {
            let r =
                Rect::from_min_size(pos2(rect.center().x - width / 2.0, y), vec2(width, height));
            y += height + gap;
            r
        })
        .collect()
}

fn header(painter: &Painter, rect: Rect, state: &MenuState, visuals: &Visuals, inworld: bool) {
    let title = state.tr(state.screen.title());
    if !title.is_empty() {
        let h = visuals.px(28.0);
        let title_rect = Rect::from_min_size(pos2(rect.min.x, rect.min.y), vec2(rect.width(), h));
        widgets::draw_text_centered(
            painter,
            title_rect,
            title,
            visuals.scale + 1,
            TEXT,
            true,
            visuals,
        );
    }
    let sep_y = rect.min.y + visuals.px(44.0);
    widgets::separator(
        painter,
        Rect::from_min_size(pos2(rect.min.x, sep_y), vec2(rect.width(), visuals.px(2.0))),
        visuals,
        inworld,
        true,
    );
}

fn footer(painter: &Painter, rect: Rect, state: &MenuState, visuals: &Visuals, inworld: bool) {
    let sep_y = rect.max.y - visuals.px(18.0);
    widgets::separator(
        painter,
        Rect::from_min_size(pos2(rect.min.x, sep_y), vec2(rect.width(), visuals.px(2.0))),
        visuals,
        inworld,
        false,
    );
    visuals.font.draw(
        painter,
        pos2(rect.min.x + visuals.px(8.0), rect.max.y - visuals.px(14.0)),
        "Minecraft Java Edition 1.21.11 - visual preview",
        visuals.scale,
        DIM,
        true,
    );
    if state.can_go_back() {
        visuals.font.draw(
            painter,
            pos2(
                rect.max.x - visuals.px(120.0),
                rect.max.y - visuals.px(14.0),
            ),
            "ESC: Back",
            visuals.scale,
            DIM,
            true,
        );
    }
}

fn draw_image(painter: &Painter, texture: &egui::TextureHandle, rect: Rect) {
    widgets::fill(painter, texture, rect, Color32::WHITE);
}

fn main_menu(
    ui: &mut Ui,
    rect: Rect,
    state: &mut MenuState,
    visuals: &Visuals,
    panorama: &mut Panorama,
) {
    backdrop(
        ui.painter(),
        rect,
        visuals,
        panorama,
        state.yaw(),
        state.pitch(),
    );

    // Wordmark and the custom edition label.
    let logo_w = rect.width() * 0.615;
    let logo_h = logo_w * 176.0 / 1024.0;
    let logo_center_y = rect.min.y + rect.height() * 0.19;
    let logo_rect = centered(rect, logo_w, logo_h, logo_center_y - rect.min.y);
    draw_image(ui.painter(), &visuals.textures.logo, logo_rect);

    let edition_w = rect.width() * 0.29;
    let edition_h = edition_w * 64.0 / 512.0;
    let edition_rect = Rect::from_center_size(
        pos2(rect.center().x, logo_rect.max.y + visuals.px(7.0)),
        vec2(edition_w, edition_h),
    );
    draw_image(ui.painter(), &visuals.textures.edition, edition_rect);

    // Yellow bouncing phrase, rotated over the right side of the logo.
    let splash_center = pos2(
        rect.center().x + logo_w * 0.45,
        logo_rect.center().y + visuals.px(18.0) + super::splash::SplashText::bounce(state.time),
    );
    let splash_scale = (rect.width() / 1280.0).clamp(0.45, 1.0);
    let splash_rect = Rect::from_center_size(
        splash_center,
        vec2(
            visuals.splash.width * splash_scale,
            visuals.splash.height * splash_scale,
        ),
    );
    let splash_image = Image::new(&visuals.splash.texture)
        .fit_to_exact_size(splash_rect.size())
        .rotate(super::splash::SplashText::angle(), vec2(0.5, 0.5));
    ui.put(splash_rect, splash_image);

    // Three large vanilla-style menu buttons.
    let button_w = visuals.px(297.0);
    let button_h = visuals.px(29.0);
    let gap = visuals.px(7.0);
    let start_y = rect.min.y + rect.height() * 0.443;
    let main_rects = [
        Rect::from_min_size(
            pos2(rect.center().x - button_w / 2.0, start_y),
            vec2(button_w, button_h),
        ),
        Rect::from_min_size(
            pos2(rect.center().x - button_w / 2.0, start_y + button_h + gap),
            vec2(button_w, button_h),
        ),
        Rect::from_min_size(
            pos2(
                rect.center().x - button_w / 2.0,
                start_y + (button_h + gap) * 2.0,
            ),
            vec2(button_w, button_h),
        ),
    ];
    let labels = [
        state.tr("Singleplayer"),
        state.tr("Multiplayer"),
        state.tr("Minecraft Realms"),
    ];
    let targets = [
        Screen::Singleplayer,
        Screen::Multiplayer,
        Screen::Multiplayer,
    ];
    for (button_rect, (label, target)) in
        main_rects.into_iter().zip(labels.into_iter().zip(targets))
    {
        if widgets::button(ui, button_rect, label, visuals, true).clicked() {
            state.go(target);
        }
    }
    draw_realms_icons(ui.painter(), main_rects[2], visuals);

    // Bottom row: icon / Options / Quit Game / icon.
    let small_w = visuals.px(31.0);
    let wide_w = visuals.px(146.0);
    let row_gap = visuals.px(3.0);
    let mid_gap = visuals.px(10.0);
    let bottom_h = visuals.px(32.0);
    let group_w = small_w * 2.0 + wide_w * 2.0 + row_gap * 2.0 + mid_gap;
    let row_y = rect.min.y + rect.height() * 0.808;
    let row_x = rect.center().x - group_w / 2.0;
    let small_left = Rect::from_min_size(pos2(row_x, row_y), vec2(small_w, bottom_h));
    let options = Rect::from_min_size(
        pos2(row_x + small_w + row_gap, row_y),
        vec2(wide_w, bottom_h),
    );
    let quit = Rect::from_min_size(
        pos2(row_x + small_w + row_gap + wide_w + mid_gap, row_y),
        vec2(wide_w, bottom_h),
    );
    let small_right = Rect::from_min_size(
        pos2(
            row_x + small_w + row_gap + wide_w + mid_gap + wide_w + row_gap,
            row_y,
        ),
        vec2(small_w, bottom_h),
    );
    if widgets::button(ui, small_left, "", visuals, true).clicked() {
        state.go(Screen::Language);
    }
    if widgets::button(ui, options, state.tr("Options..."), visuals, true).clicked() {
        state.go(Screen::Options);
    }
    if widgets::button(ui, quit, state.tr("Quit Game"), visuals, true).clicked() {
        super::launch::quit_to_launcher();
    }
    widgets::button(ui, small_right, "", visuals, true);
    draw_bottom_icons(ui.painter(), small_left, small_right, visuals);

    // Vanilla-style footer text.
    let font_scale = visuals.scale + 2;
    let font_y = rect.max.y - visuals.px(15.0);
    visuals.font.draw(
        ui.painter(),
        pos2(rect.min.x + visuals.px(3.0), font_y),
        "Minecraft 1.21.11",
        font_scale,
        DIM,
        true,
    );
    let copyright = "Copyright Mojang AB. Do not distribute!";
    let copyright_w = visuals.font.width(copyright, font_scale);
    visuals.font.draw(
        ui.painter(),
        pos2(rect.max.x - copyright_w - visuals.px(5.0), font_y),
        copyright,
        font_scale,
        DIM,
        true,
    );
}

fn draw_realms_icons(painter: &Painter, button: Rect, visuals: &Visuals) {
    let unit = visuals.px(2.0);
    let y = button.center().y;
    let gem_x = button.max.x - visuals.px(34.0);
    let gem = [
        (0, -3, Color32::from_rgb(150, 255, 225)),
        (-1, -2, Color32::from_rgb(80, 225, 195)),
        (0, -2, Color32::from_rgb(180, 255, 235)),
        (1, -2, Color32::from_rgb(45, 170, 155)),
        (-2, -1, Color32::from_rgb(45, 150, 140)),
        (-1, -1, Color32::from_rgb(100, 240, 210)),
        (0, -1, Color32::from_rgb(200, 255, 240)),
        (1, -1, Color32::from_rgb(70, 210, 185)),
        (2, -1, Color32::from_rgb(25, 120, 115)),
        (-2, 0, Color32::from_rgb(30, 130, 125)),
        (-1, 0, Color32::from_rgb(90, 225, 195)),
        (0, 0, Color32::from_rgb(170, 255, 230)),
        (1, 0, Color32::from_rgb(60, 195, 170)),
        (2, 0, Color32::from_rgb(20, 110, 105)),
        (-1, 1, Color32::from_rgb(35, 140, 130)),
        (0, 1, Color32::from_rgb(110, 235, 205)),
        (1, 1, Color32::from_rgb(30, 125, 120)),
        (0, 2, Color32::from_rgb(25, 115, 110)),
    ];
    for (dx, dy, color) in gem {
        painter.rect_filled(
            Rect::from_min_size(
                pos2(gem_x + dx as f32 * unit, y + dy as f32 * unit),
                vec2(unit, unit),
            ),
            egui::CornerRadius::ZERO,
            color,
        );
    }

    let book_x = button.max.x - visuals.px(18.0);
    let book_y = y - visuals.px(8.0);
    let book_w = visuals.px(15.0);
    let book_h = visuals.px(16.0);
    painter.rect_filled(
        Rect::from_min_size(
            pos2(book_x - visuals.px(1.0), book_y - visuals.px(1.0)),
            vec2(book_w + visuals.px(2.0), book_h + visuals.px(2.0)),
        ),
        egui::CornerRadius::ZERO,
        Color32::from_rgb(25, 25, 25),
    );
    painter.rect_filled(
        Rect::from_min_size(pos2(book_x, book_y), vec2(book_w, book_h)),
        egui::CornerRadius::ZERO,
        Color32::from_rgb(235, 232, 220),
    );
    painter.rect_filled(
        Rect::from_min_size(pos2(book_x, book_y), vec2(visuals.px(4.0), book_h)),
        egui::CornerRadius::ZERO,
        Color32::from_rgb(150, 55, 45),
    );
    for i in 1..4 {
        painter.rect_filled(
            Rect::from_min_size(
                pos2(
                    book_x + visuals.px(5.0),
                    book_y + visuals.px(2.0 + i as f32 * 3.0),
                ),
                vec2(book_w - visuals.px(6.0), visuals.px(1.0)),
            ),
            egui::CornerRadius::ZERO,
            Color32::from_rgb(150, 150, 145),
        );
    }
}

fn draw_bottom_icons(painter: &Painter, left: Rect, right: Rect, visuals: &Visuals) {
    let unit = visuals.px(2.0);
    let lc = left.center();
    // Pixel globe: blue sphere, green land masses and a light highlight.
    for dy in -7..=7 {
        for dx in -7..=7 {
            if dx * dx + dy * dy > 49 {
                continue;
            }
            let land = (dx == -4 && (dy == -3 || dy == -2 || dy == -1))
                || (dx == -3 && dy == -2)
                || (dx == 1 && (dy == -4 || dy == -3 || dy == -2))
                || (dx == 2 && (dy == -3 || dy == -2 || dy == -1 || dy == 0))
                || (dx == 3 && dy == -1)
                || (dx == -2 && (dy == 2 || dy == 3))
                || (dx == -1 && dy == 3)
                || (dx == 4 && dy == 2);
            let color = if land {
                Color32::from_rgb(80, 170, 90)
            } else if dx < -2 && dy < -2 {
                Color32::from_rgb(130, 190, 235)
            } else {
                Color32::from_rgb(45, 110, 190)
            };
            painter.rect_filled(
                Rect::from_min_size(
                    pos2(lc.x + dx as f32 * unit, lc.y + dy as f32 * unit),
                    vec2(unit, unit),
                ),
                egui::CornerRadius::ZERO,
                color,
            );
        }
    }

    let rc = right.center();
    for (dx, dy) in [
        (-1, -2),
        (0, -2),
        (1, -2),
        (-2, -1),
        (2, -1),
        (-1, 0),
        (0, 0),
        (1, 0),
        (-1, 1),
        (1, 1),
        (-1, 2),
        (1, 2),
    ] {
        painter.rect_filled(
            Rect::from_min_size(
                pos2(rc.x + dx as f32 * unit, rc.y + dy as f32 * unit),
                vec2(unit, unit),
            ),
            egui::CornerRadius::ZERO,
            Color32::from_rgb(225, 225, 220),
        );
    }
}

fn loading(painter: &Painter, rect: Rect, state: &MenuState, visuals: &Visuals) {
    let _ = state;
    // The supplied splash texture already contains the red background, Mojang Studios lockup and
    // progress bar exactly as they should appear.
    draw_image(painter, &visuals.textures.loading, rect);
}

fn multiplayer(
    ui: &mut Ui,
    rect: Rect,
    state: &mut MenuState,
    visuals: &Visuals,
    panorama: &mut Panorama,
) {
    backdrop(
        ui.painter(),
        rect,
        visuals,
        panorama,
        state.yaw(),
        state.pitch(),
    );
    ui.painter().rect_filled(
        rect,
        egui::CornerRadius::ZERO,
        Color32::from_black_alpha(80),
    );
    header(ui.painter(), rect, state, visuals, false);

    // Empty server list: only the LAN scan message and bouncing dots are shown.
    let list = Rect::from_min_max(
        pos2(
            rect.min.x + rect.width() * 0.14,
            rect.min.y + rect.height() * 0.12,
        ),
        pos2(
            rect.max.x - rect.width() * 0.14,
            rect.min.y + rect.height() * 0.75,
        ),
    );
    widgets::list_background(ui.painter(), list, visuals, false);
    visuals.font.draw_centered(
        ui.painter(),
        Rect::from_center_size(
            pos2(rect.center().x, rect.min.y + rect.height() * 0.33),
            vec2(rect.width() * 0.8, visuals.px(18.0)),
        ),
        state.tr("Scanning for games on your local network"),
        visuals.scale + 1,
        TEXT,
        true,
    );
    for i in 0..3 {
        let offset = (state.time * 3.0 + i as f32 * 0.9).sin() * visuals.px(2.0);
        let dot = Rect::from_center_size(
            pos2(
                rect.center().x + (i as f32 - 1.0) * visuals.px(9.0),
                rect.min.y + rect.height() * 0.40 + offset,
            ),
            vec2(visuals.px(3.0), visuals.px(3.0)),
        );
        ui.painter()
            .rect_filled(dot, egui::CornerRadius::ZERO, Color32::WHITE);
    }

    let sep_y = rect.min.y + rect.height() * 0.75;
    ui.painter().rect_filled(
        Rect::from_min_size(pos2(rect.min.x, sep_y), vec2(rect.width(), visuals.px(1.0))),
        egui::CornerRadius::ZERO,
        Color32::from_gray(70),
    );

    let x0 = rect.min.x + rect.width() * 0.14;
    let gap = rect.width() * 0.008;
    let top_w = rect.width() * 0.235;
    let btn_h = rect.height() * 0.09;
    let row1 = rect.min.y + rect.height() * 0.775;
    widgets::button(
        ui,
        Rect::from_min_size(pos2(x0, row1), vec2(top_w, btn_h)),
        state.tr("Join Server"),
        visuals,
        false,
    );
    widgets::button(
        ui,
        Rect::from_min_size(pos2(x0 + top_w + gap, row1), vec2(top_w, btn_h)),
        state.tr("Direct Connection"),
        visuals,
        true,
    );
    widgets::button(
        ui,
        Rect::from_min_size(pos2(x0 + (top_w + gap) * 2.0, row1), vec2(top_w, btn_h)),
        state.tr("Add Server"),
        visuals,
        true,
    );

    let row2 = rect.min.y + rect.height() * 0.885;
    let small_w = rect.width() * 0.176;
    let wide_w = rect.width() * 0.18;
    widgets::button(
        ui,
        Rect::from_min_size(pos2(x0, row2), vec2(small_w, btn_h)),
        state.tr("Edit"),
        visuals,
        false,
    );
    widgets::button(
        ui,
        Rect::from_min_size(pos2(x0 + small_w + gap, row2), vec2(small_w, btn_h)),
        state.tr("Delete"),
        visuals,
        false,
    );
    widgets::button(
        ui,
        Rect::from_min_size(pos2(x0 + (small_w + gap) * 2.0, row2), vec2(wide_w, btn_h)),
        state.tr("Refresh"),
        visuals,
        true,
    );
    if widgets::button(
        ui,
        Rect::from_min_size(
            pos2(x0 + (small_w + gap) * 2.0 + wide_w + gap, row2),
            vec2(wide_w, btn_h),
        ),
        state.tr("Back"),
        visuals,
        true,
    )
    .clicked()
    {
        state.back();
    }
}
fn world_editor_scaffold(
    ui: &mut Ui,
    rect: Rect,
    state: &mut MenuState,
    visuals: &Visuals,
    panorama: &mut Panorama,
    settings_mode: bool,
) {
    backdrop(
        ui.painter(),
        rect,
        visuals,
        panorama,
        state.yaw(),
        state.pitch(),
    );
    header(ui.painter(), rect, state, visuals, false);
    footer(ui.painter(), rect, state, visuals, false);

    let top = rect.min.y + visuals.px(54.0);
    let bottom = rect.max.y - visuals.px(26.0);
    let side = visuals.px(12.0);
    let gap = visuals.px(8.0);
    let left_w = (rect.width() - side * 2.0 - gap) * 0.42;
    let left = Rect::from_min_max(
        pos2(rect.min.x + side, top),
        pos2(rect.min.x + side + left_w, bottom),
    );
    let right = Rect::from_min_max(pos2(left.max.x + gap, top), pos2(rect.max.x - side, bottom));
    widgets::panel(ui.painter(), left, visuals, false);
    widgets::panel(ui.painter(), right, visuals, false);

    let field_w = left.width() - visuals.px(20.0);
    let field_h = visuals.px(20.0);
    let mut y = left.min.y + visuals.px(24.0);
    widgets::label(
        ui.painter(),
        "World Name",
        left.min + vec2(visuals.px(10.0), y),
        visuals,
        TEXT,
    );
    y += visuals.px(12.0);
    let name_rect = Rect::from_min_size(
        pos2(left.min.x + visuals.px(10.0), y),
        vec2(field_w, field_h),
    );
    widgets::editable_text_field(
        ui,
        name_rect,
        &mut state.world_name,
        &mut state.name_cursor,
        "world-name",
        "World Name",
        visuals,
    );
    y += field_h + visuals.px(12.0);
    widgets::label(
        ui.painter(),
        "Seed",
        left.min + vec2(visuals.px(10.0), y),
        visuals,
        TEXT,
    );
    y += visuals.px(12.0);
    let seed_rect = Rect::from_min_size(
        pos2(left.min.x + visuals.px(10.0), y),
        vec2(field_w, field_h),
    );
    widgets::editable_text_field(
        ui,
        seed_rect,
        &mut state.seed,
        &mut state.seed_cursor,
        "seed",
        "Leave blank for a random seed",
        visuals,
    );
    y += field_h + visuals.px(18.0);
    let bw = field_w.min(visuals.px(200.0));
    let world_type = format!(
        "World Type: {}",
        [
            "Default",
            "Superflat",
            "Large Biomes",
            "AMPLIFIED",
            "Single Biome",
        ][state.settings.world_type as usize % 5]
    );
    if widgets::button(
        ui,
        Rect::from_min_size(
            pos2(left.min.x + visuals.px(10.0), y),
            vec2(bw, visuals.px(20.0)),
        ),
        &world_type,
        visuals,
        true,
    )
    .clicked()
    {
        state.settings.world_type = (state.settings.world_type + 1) % 5;
    }
    y += visuals.px(26.0);
    let structures = if state.settings.generate_structures {
        "Structures: On"
    } else {
        "Structures: Off"
    };
    widgets::label(
        ui.painter(),
        structures,
        left.min + vec2(visuals.px(10.0), y),
        visuals,
        DIM,
    );

    let tab_y = right.min.y + visuals.px(8.0);
    widgets::label(
        ui.painter(),
        if settings_mode {
            "World Settings"
        } else {
            "Create World Settings"
        },
        right.min + vec2(visuals.px(12.0), tab_y),
        visuals,
        GOLD,
    );
    widgets::separator(
        ui.painter(),
        Rect::from_min_size(
            pos2(right.min.x, tab_y + visuals.px(14.0)),
            vec2(right.width(), visuals.px(2.0)),
        ),
        visuals,
        false,
        true,
    );

    let row_h = visuals.px(30.0);
    let mut ry = tab_y + visuals.px(24.0);
    let difficulty = ["Peaceful", "Easy", "Normal", "Hard"][state.settings.difficulty as usize];
    draw_setting_button(
        ui,
        right,
        visuals,
        CycleSetting {
            y: &mut ry,
            row_h,
            text: &format!("Difficulty: {difficulty}"),
            value: &mut state.settings.difficulty,
            variants: 4,
        },
    );
    let gamemode =
        ["Survival", "Creative", "Adventure", "Spectator"][state.settings.game_mode as usize % 4];
    draw_setting_button(
        ui,
        right,
        visuals,
        CycleSetting {
            y: &mut ry,
            row_h,
            text: &format!("Game Mode: {gamemode}"),
            value: &mut state.settings.game_mode,
            variants: 4,
        },
    );
    let cheat_rect = Rect::from_min_size(
        pos2(right.min.x + visuals.px(12.0), ry),
        vec2(visuals.px(20.0), visuals.px(20.0)),
    );
    if widgets::checkbox(ui, cheat_rect, state.settings.allow_cheats, visuals).clicked() {
        state.settings.allow_cheats = !state.settings.allow_cheats;
    }
    widgets::label(
        ui.painter(),
        "Allow Cheats",
        cheat_rect.max + vec2(visuals.px(8.0), -visuals.px(16.0)),
        visuals,
        TEXT,
    );
    ry += row_h;
    widgets::label(
        ui.painter(),
        "World generation is not performed in this visual preview.",
        right.min + vec2(visuals.px(12.0), ry),
        visuals,
        DIM,
    );

    let bh = visuals.px(20.0);
    let bw = visuals.px(200.0).min(right.width() - visuals.px(24.0));
    let by = bottom - bh - visuals.px(6.0);
    if widgets::button(
        ui,
        Rect::from_min_size(
            pos2(right.min.x + visuals.px(12.0), by - bh - visuals.px(4.0)),
            vec2(bw, bh),
        ),
        if settings_mode {
            "Done"
        } else {
            state.tr("Create New World")
        },
        visuals,
        true,
    )
    .clicked()
    {
        state.go(Screen::Pause);
    }
    if widgets::button(
        ui,
        Rect::from_min_size(pos2(right.min.x + visuals.px(12.0), by), vec2(bw, bh)),
        state.tr("Cancel"),
        visuals,
        true,
    )
    .clicked()
    {
        state.back();
    }
    if !settings_mode
        && widgets::button(
            ui,
            Rect::from_min_size(
                pos2(left.min.x + visuals.px(10.0), bottom - bh - visuals.px(6.0)),
                vec2(bw, bh),
            ),
            "More Options",
            visuals,
            true,
        )
        .clicked()
    {
        state.go(Screen::WorldSettings);
    }
}

/// Parameters for one cycling world-setting row.
struct CycleSetting<'a> {
    /// Current vertical cursor, advanced after drawing.
    y: &'a mut f32,
    /// Row height in screen pixels.
    row_h: f32,
    /// Button label.
    text: &'a str,
    /// Value advanced by one variant on click.
    value: &'a mut u8,
    /// Number of possible values.
    variants: u8,
}

fn draw_setting_button(ui: &mut Ui, area: Rect, visuals: &Visuals, setting: CycleSetting<'_>) {
    let bw = area.width() - visuals.px(24.0);
    if widgets::button(
        ui,
        Rect::from_min_size(
            pos2(area.min.x + visuals.px(12.0), *setting.y),
            vec2(bw, visuals.px(20.0)),
        ),
        setting.text,
        visuals,
        true,
    )
    .clicked()
    {
        *setting.value = (*setting.value + 1) % setting.variants;
    }
    *setting.y += setting.row_h;
}

fn create_world(
    ui: &mut Ui,
    rect: Rect,
    state: &mut MenuState,
    visuals: &Visuals,
    panorama: &mut Panorama,
) {
    backdrop(
        ui.painter(),
        rect,
        visuals,
        panorama,
        state.yaw(),
        state.pitch(),
    );
    ui.painter().rect_filled(
        rect,
        egui::CornerRadius::ZERO,
        Color32::from_black_alpha(90),
    );

    // Game / World / More tabs. Clicking a tab switches the panel below it.
    let tab_y = rect.min.y + rect.height() * 0.004;
    let tab_h = rect.height() * 0.086;
    let tabs = [
        (state.tr("Game"), rect.width() * 0.069, rect.width() * 0.283),
        (
            state.tr("World"),
            rect.width() * 0.356,
            rect.width() * 0.293,
        ),
        (state.tr("More"), rect.width() * 0.652, rect.width() * 0.282),
    ];
    let tab_rects: Vec<(Rect, &str)> = tabs
        .iter()
        .map(|(label, x, w)| {
            (
                Rect::from_min_size(pos2(rect.min.x + x, tab_y), vec2(*w, tab_h)),
                *label,
            )
        })
        .collect();
    for (index, (tab, label)) in tab_rects.iter().enumerate() {
        let response = ui.interact(*tab, ui.id().with(("world-tab", index)), Sense::click());
        if response.clicked() {
            state.world_tab = index as u8;
        }
        let selected = state.world_tab as usize == index;
        ui.painter()
            .rect_filled(*tab, egui::CornerRadius::ZERO, Color32::from_gray(12));
        ui.painter().rect_stroke(
            *tab,
            egui::CornerRadius::ZERO,
            (1.0, Color32::from_gray(110)),
            egui::StrokeKind::Inside,
        );
        visuals
            .font
            .draw_centered(ui.painter(), *tab, label, visuals.scale + 1, TEXT, true);
        if selected {
            let underline = Rect::from_center_size(
                pos2(tab.center().x, tab.max.y - visuals.px(1.0)),
                vec2(visuals.px(40.0), visuals.px(1.0)),
            );
            ui.painter()
                .rect_filled(underline, egui::CornerRadius::ZERO, Color32::WHITE);
        }
    }

    let field_x = rect.min.x + rect.width() * 0.257;
    let field_w = rect.width() * 0.487;

    if state.world_tab == 0 {
        let label_y = rect.min.y + rect.height() * 0.143;
        visuals.font.draw(
            ui.painter(),
            pos2(field_x, label_y),
            state.tr("World Name"),
            visuals.scale + 1,
            TEXT,
            true,
        );

        let field_rect = Rect::from_min_size(
            pos2(field_x, rect.min.y + rect.height() * 0.197),
            vec2(field_w, rect.height() * 0.082),
        );
        let name_placeholder = state.tr("World Name");
        widgets::editable_text_field(
            ui,
            field_rect,
            &mut state.world_name,
            &mut state.name_cursor,
            "world-name",
            name_placeholder,
            visuals,
        );

        let button_y = rect.min.y + rect.height() * 0.313;
        let button_h = rect.height() * 0.078;
        let button_step = rect.height() * 0.117;
        let modes = ["Survival", "Creative", "Adventure", "Spectator"];
        let mode = format!(
            "{}: {}",
            state.tr("Game Mode"),
            modes[state.settings.game_mode as usize % 4]
        );
        if widgets::button(
            ui,
            Rect::from_min_size(pos2(field_x, button_y), vec2(field_w, button_h)),
            &mode,
            visuals,
            true,
        )
        .clicked()
        {
            state.settings.game_mode = (state.settings.game_mode + 1) % 4;
        }
        let difficulty =
            ["Peaceful", "Easy", "Normal", "Hard"][state.settings.difficulty as usize % 4];
        if widgets::button(
            ui,
            Rect::from_min_size(
                pos2(field_x, button_y + button_step),
                vec2(field_w, button_h),
            ),
            &format!("{}: {}", state.tr("Difficulty"), difficulty),
            visuals,
            true,
        )
        .clicked()
        {
            state.settings.difficulty = (state.settings.difficulty + 1) % 4;
        }
        let commands = if state.settings.allow_cheats {
            "ON"
        } else {
            "OFF"
        };
        if widgets::button(
            ui,
            Rect::from_min_size(
                pos2(field_x, button_y + button_step * 2.0),
                vec2(field_w, button_h),
            ),
            &format!("{}: {}", state.tr("Allow Commands"), commands),
            visuals,
            true,
        )
        .clicked()
        {
            state.settings.allow_cheats = !state.settings.allow_cheats;
        }
    } else if state.world_tab == 1 {
        // World tab: world type, seed, structures and bonus chest.
        let wx = rect.width() * 0.06;
        let ww = rect.width() * 0.88;
        let types = [
            "Default",
            "Superflat",
            "Large Biomes",
            "AMPLIFIED",
            "Single Biome",
        ];
        let type_text = format!(
            "{}: {}",
            state.tr("World Type"),
            types[state.settings.world_type as usize % 5]
        );
        let top_y = rect.min.y + rect.height() * 0.13;
        let top_h = rect.height() * 0.085;
        if widgets::button(
            ui,
            Rect::from_min_size(pos2(wx, top_y), vec2(ww * 0.48, top_h)),
            &type_text,
            visuals,
            true,
        )
        .clicked()
        {
            state.settings.world_type = (state.settings.world_type + 1) % 5;
        }
        widgets::button(
            ui,
            Rect::from_min_size(pos2(wx + ww * 0.52, top_y), vec2(ww * 0.48, top_h)),
            state.tr("Customize"),
            visuals,
            true,
        );

        let seed_label_y = top_y + top_h + rect.height() * 0.03;
        visuals.font.draw(
            ui.painter(),
            pos2(wx, seed_label_y),
            state.tr("Seed for the world generator"),
            visuals.scale + 1,
            TEXT,
            true,
        );
        let seed_rect = Rect::from_min_size(
            pos2(wx, seed_label_y + rect.height() * 0.045),
            vec2(ww, rect.height() * 0.12),
        );
        let seed_placeholder = state.tr("Leave blank for a random seed");
        widgets::editable_text_field(
            ui,
            seed_rect,
            &mut state.seed,
            &mut state.seed_cursor,
            "seed",
            seed_placeholder,
            visuals,
        );

        let toggle_x = rect.max.x - wx - ww * 0.11;
        let toggle_w = ww * 0.11;
        let row_h = rect.height() * 0.085;
        let mut row_y = seed_rect.max.y + rect.height() * 0.035;

        visuals.font.draw(
            ui.painter(),
            pos2(wx, row_y + visuals.px(2.0)),
            state.tr("Generate Structures"),
            visuals.scale + 1,
            TEXT,
            true,
        );
        let structures = if state.settings.generate_structures {
            "ON"
        } else {
            "OFF"
        };
        if widgets::button(
            ui,
            Rect::from_min_size(pos2(toggle_x, row_y), vec2(toggle_w, row_h)),
            structures,
            visuals,
            true,
        )
        .clicked()
        {
            state.settings.generate_structures = !state.settings.generate_structures;
        }

        row_y += row_h + rect.height() * 0.025;
        visuals.font.draw(
            ui.painter(),
            pos2(wx, row_y + visuals.px(2.0)),
            state.tr("Bonus Chest"),
            visuals.scale + 1,
            TEXT,
            true,
        );
        let bonus = if state.settings.bonus_chest {
            "ON"
        } else {
            "OFF"
        };
        if widgets::button(
            ui,
            Rect::from_min_size(pos2(toggle_x, row_y), vec2(toggle_w, row_h)),
            bonus,
            visuals,
            true,
        )
        .clicked()
        {
            state.settings.bonus_chest = !state.settings.bonus_chest;
        }
    } else {
        // More tab: Game Rules / Experiments / Data Packs.
        let button_y = rect.min.y + rect.height() * 0.170;
        let button_h = rect.height() * 0.078;
        let button_step = rect.height() * 0.112;
        let more_labels = [
            state.tr("Game Rules"),
            state.tr("Experiments"),
            state.tr("Data Packs"),
        ];
        for (i, label) in more_labels.iter().enumerate() {
            widgets::button(
                ui,
                Rect::from_min_size(
                    pos2(field_x, button_y + button_step * i as f32),
                    vec2(field_w, button_h),
                ),
                label,
                visuals,
                true,
            );
        }
    }

    let sep_y = rect.min.y + rect.height() * 0.857;
    ui.painter().rect_filled(
        Rect::from_min_size(pos2(rect.min.x, sep_y), vec2(rect.width(), visuals.px(1.0))),
        egui::CornerRadius::ZERO,
        Color32::from_gray(55),
    );

    let bottom_y = rect.min.y + rect.height() * 0.889;
    let bottom_w = rect.width() * 0.352;
    let bottom_h = rect.height() * 0.080;
    let create_x = rect.min.x + rect.width() * 0.14;
    let cancel_x = rect.min.x + rect.width() * 0.51;
    if widgets::button(
        ui,
        Rect::from_min_size(pos2(create_x, bottom_y), vec2(bottom_w, bottom_h)),
        state.tr("Create New World"),
        visuals,
        true,
    )
    .clicked()
    {
        state.go(Screen::Pause);
    }
    if widgets::button(
        ui,
        Rect::from_min_size(pos2(cancel_x, bottom_y), vec2(bottom_w, bottom_h)),
        state.tr("Cancel"),
        visuals,
        true,
    )
    .clicked()
    {
        state.back();
    }
}

fn world_settings(
    ui: &mut Ui,
    rect: Rect,
    state: &mut MenuState,
    visuals: &Visuals,
    panorama: &mut Panorama,
) {
    world_editor_scaffold(ui, rect, state, visuals, panorama, true);
}

fn options(
    ui: &mut Ui,
    rect: Rect,
    state: &mut MenuState,
    visuals: &Visuals,
    panorama: &mut Panorama,
) {
    backdrop(
        ui.painter(),
        rect,
        visuals,
        panorama,
        state.yaw(),
        state.pitch(),
    );
    header(ui.painter(), rect, state, visuals, false);

    let col_w = rect.width() * 0.40;
    let col_gap = rect.width() * 0.03;
    let group_w = col_w * 2.0 + col_gap;
    let left_x = rect.center().x - group_w / 2.0;
    let right_x = left_x + col_w + col_gap;
    let bh = rect.height() * 0.083;
    let gap = rect.height() * 0.021;
    let top = rect.min.y + rect.height() * 0.095;
    let rows_top = rect.min.y + rect.height() * 0.36;

    // FOV slider and Online button.
    let fov_rect = Rect::from_min_size(pos2(left_x, top), vec2(col_w, bh));
    let mut fov_fraction = (state.settings.fov.saturating_sub(30) as f32) / 80.0;
    widgets::slider(ui, fov_rect, &mut fov_fraction, visuals);
    state.settings.fov = 30 + (fov_fraction * 80.0).round().clamp(0.0, 80.0) as u8;
    let fov_text = if state.settings.fov >= 110 {
        "FOV: Quake Pro".to_string()
    } else {
        format!("FOV: {}", state.settings.fov)
    };
    widgets::draw_text_centered(
        ui.painter(),
        fov_rect,
        &fov_text,
        visuals.scale + 1,
        TEXT,
        true,
        visuals,
    );
    if widgets::button(
        ui,
        Rect::from_min_size(pos2(right_x, top), vec2(col_w, bh)),
        state.tr("Online..."),
        visuals,
        true,
    )
    .clicked()
    {
        state.go(Screen::OnlineOptions);
    }

    let rows: [OptionRow; 5] = [
        (
            "Skin Customization...",
            "Music & Sounds...",
            Some(Screen::SkinCustomization),
            None,
            true,
        ),
        (
            "Video Settings...",
            "Controls...",
            Some(Screen::Video),
            Some(Screen::Controls),
            true,
        ),
        (
            "Language...",
            "Chat Settings...",
            Some(Screen::Language),
            None,
            true,
        ),
        (
            "Resource Packs...",
            "Accessibility Settings...",
            None,
            None,
            true,
        ),
        (
            "Telemetry Data...",
            "Credits & Attribution...",
            None,
            Some(Screen::Credits),
            false,
        ),
    ];
    for (i, (left, right, left_target, right_target, enabled)) in rows.into_iter().enumerate() {
        let y = rows_top + (bh + gap) * i as f32;
        if widgets::button(
            ui,
            Rect::from_min_size(pos2(left_x, y), vec2(col_w, bh)),
            state.tr(left),
            visuals,
            enabled,
        )
        .clicked()
            && let Some(screen) = left_target
        {
            state.go(screen);
        }
        if widgets::button(
            ui,
            Rect::from_min_size(pos2(right_x, y), vec2(col_w, bh)),
            state.tr(right),
            visuals,
            true,
        )
        .clicked()
            && let Some(screen) = right_target
        {
            state.go(screen);
        }
    }

    let done_y = rect.max.y - bh - rect.height() * 0.02;
    if widgets::button(
        ui,
        Rect::from_center_size(pos2(rect.center().x, done_y), vec2(col_w, bh)),
        state.tr("Done"),
        visuals,
        true,
    )
    .clicked()
    {
        state.back();
    }
}
fn full_menu_scaffold(
    ui: &mut Ui,
    rect: Rect,
    state: &mut MenuState,
    visuals: &Visuals,
    panorama: &mut Panorama,
) {
    backdrop(
        ui.painter(),
        rect,
        visuals,
        panorama,
        state.yaw(),
        state.pitch(),
    );
    header(ui.painter(), rect, state, visuals, false);
    footer(ui.painter(), rect, state, visuals, false);
    let panel = Rect::from_center_size(
        rect.center(),
        vec2(
            (visuals.px(320.0)).min(rect.width() - visuals.px(20.0)),
            (rect.height() - visuals.px(70.0)).max(visuals.px(120.0)),
        ),
    );
    widgets::panel(ui.painter(), panel, visuals, false);
}

fn settings_row(
    ui: &mut Ui,
    area: Rect,
    y: f32,
    label: &str,
    visuals: &Visuals,
    control: impl FnOnce(&mut Ui, Rect),
) {
    let line = Rect::from_min_size(
        pos2(area.min.x + visuals.px(12.0), y + visuals.px(4.0)),
        vec2(area.width() * 0.45, visuals.px(14.0)),
    );
    visuals
        .font
        .draw(ui.painter(), line.min, label, visuals.scale, TEXT, true);
    let control_rect = Rect::from_min_size(
        pos2(area.center().x + visuals.px(10.0), y),
        vec2(area.width() * 0.44, visuals.px(20.0)),
    );
    control(ui, control_rect);
}

fn video(
    ui: &mut Ui,
    rect: Rect,
    state: &mut MenuState,
    visuals: &Visuals,
    panorama: &mut Panorama,
) {
    full_menu_scaffold(ui, rect, state, visuals, panorama);
    let area = Rect::from_center_size(
        rect.center(),
        vec2(
            (visuals.px(320.0)).min(rect.width() - visuals.px(20.0)),
            (rect.height() - visuals.px(70.0)).max(visuals.px(120.0)),
        ),
    );
    let mut y = area.min.y + visuals.px(16.0);
    let step = visuals.px(32.0);
    let graphics = ["Fast", "Balanced", "Fancy"];
    settings_row(ui, area, y, "Graphics", visuals, |ui, r| {
        let text = format!("Graphics: {}", graphics[state.settings.graphics as usize]);
        if widgets::button(ui, r, &text, visuals, true).clicked() {
            state.settings.graphics = (state.settings.graphics + 1) % 3;
        }
    });
    y += step;
    settings_row(ui, area, y, "Render Distance", visuals, |ui, r| {
        let mut distance =
            (state.settings.render_distance.saturating_sub(2) as f32 / 30.0).min(1.0);
        widgets::slider(ui, r, &mut distance, visuals);
        state.settings.render_distance = 2 + (distance * 30.0).round().clamp(0.0, 30.0) as u8;
    });
    y += step;
    settings_row(ui, area, y, "Smooth Lighting", visuals, |ui, r| {
        widgets::slider(ui, r, &mut state.settings.smooth_lighting, visuals);
    });
    y += step;
    settings_row(ui, area, y, "GUI Scale", visuals, |ui, r| {
        let labels = ["Auto", "1", "2", "3"];
        let text = format!("GUI Scale: {}", labels[state.settings.gui_scale as usize]);
        if widgets::button(ui, r, &text, visuals, true).clicked() {
            state.settings.gui_scale = (state.settings.gui_scale + 1) % labels.len() as u8;
        }
    });
    y += step;
    settings_row(ui, area, y, "VSync", visuals, |ui, r| {
        let check = Rect::from_min_size(r.min, vec2(visuals.px(20.0), visuals.px(20.0)));
        if widgets::checkbox(ui, check, state.settings.vsync, visuals).clicked() {
            state.settings.vsync = !state.settings.vsync;
        }
    });
    y += step;
    settings_row(ui, area, y, "Fullscreen", visuals, |ui, r| {
        let check = Rect::from_min_size(r.min, vec2(visuals.px(20.0), visuals.px(20.0)));
        if widgets::checkbox(ui, check, state.settings.fullscreen, visuals).clicked() {
            state.settings.fullscreen = !state.settings.fullscreen;
        }
    });
    let bw = visuals.px(200.0);
    if widgets::button(
        ui,
        Rect::from_center_size(
            pos2(rect.center().x, area.max.y - visuals.px(14.0)),
            vec2(bw, visuals.px(20.0)),
        ),
        "Done",
        visuals,
        true,
    )
    .clicked()
    {
        state.back();
    }
}

fn settings_page(
    ui: &mut Ui,
    rect: Rect,
    state: &mut MenuState,
    visuals: &Visuals,
    panorama: &mut Panorama,
) {
    backdrop(
        ui.painter(),
        rect,
        visuals,
        panorama,
        state.yaw(),
        state.pitch(),
    );
    header(ui.painter(), rect, state, visuals, false);
    let line_y = rect.max.y - rect.height() * 0.13;
    ui.painter().rect_filled(
        Rect::from_min_size(
            pos2(rect.min.x, line_y),
            vec2(rect.width(), visuals.px(1.0)),
        ),
        egui::CornerRadius::ZERO,
        Color32::from_gray(70),
    );
}

fn settings_done(ui: &mut Ui, rect: Rect, state: &mut MenuState, visuals: &Visuals) -> bool {
    let bh = rect.height() * 0.072;
    widgets::button(
        ui,
        Rect::from_center_size(
            pos2(rect.center().x, rect.max.y - bh - rect.height() * 0.02),
            vec2(rect.width() * 0.30, bh),
        ),
        state.tr("Done"),
        visuals,
        true,
    )
    .clicked()
}

fn centered_columns(rect: Rect) -> (f32, f32, f32) {
    let col_w = rect.width() * 0.40;
    let gap = rect.width() * 0.03;
    let group = col_w * 2.0 + gap;
    let left = rect.center().x - group / 2.0;
    (left, left + col_w + gap, col_w)
}

fn toggle_label(prefix: &str, value: bool) -> String {
    format!("{}: {}", prefix, if value { "ON" } else { "OFF" })
}

fn controls(
    ui: &mut Ui,
    rect: Rect,
    state: &mut MenuState,
    visuals: &Visuals,
    panorama: &mut Panorama,
) {
    settings_page(ui, rect, state, visuals, panorama);
    let (left_x, right_x, col_w) = centered_columns(rect);
    let bh = rect.height() * 0.075;
    let gap = rect.height() * 0.018;
    let top = rect.min.y + rect.height() * 0.13;

    widgets::button(
        ui,
        Rect::from_min_size(pos2(left_x, top), vec2(col_w, bh)),
        state.tr("Mouse Settings..."),
        visuals,
        true,
    );
    widgets::button(
        ui,
        Rect::from_min_size(pos2(right_x, top), vec2(col_w, bh)),
        state.tr("Key Binds..."),
        visuals,
        true,
    );

    let row1 = top + bh + gap;
    let sneak = if state.sneak_hold { "Hold" } else { "Toggle" };
    if widgets::button(
        ui,
        Rect::from_min_size(pos2(left_x, row1), vec2(col_w, bh)),
        &format!("Sneak: {sneak}"),
        visuals,
        true,
    )
    .clicked()
    {
        state.sneak_hold = !state.sneak_hold;
    }
    let sprint = if state.sprint_toggle {
        "Toggle"
    } else {
        "Hold"
    };
    if widgets::button(
        ui,
        Rect::from_min_size(pos2(right_x, row1), vec2(col_w, bh)),
        &format!("Sprint: {sprint}"),
        visuals,
        true,
    )
    .clicked()
    {
        state.sprint_toggle = !state.sprint_toggle;
    }

    let row2 = row1 + bh + gap;
    let attack = if state.attack_hold { "Hold" } else { "Toggle" };
    if widgets::button(
        ui,
        Rect::from_min_size(pos2(left_x, row2), vec2(col_w, bh)),
        &format!("Attack/Destroy: {attack}"),
        visuals,
        true,
    )
    .clicked()
    {
        state.attack_hold = !state.attack_hold;
    }
    let use_item = if state.use_hold { "Hold" } else { "Toggle" };
    if widgets::button(
        ui,
        Rect::from_min_size(pos2(right_x, row2), vec2(col_w, bh)),
        &format!("Use Item/Place Block: {use_item}"),
        visuals,
        true,
    )
    .clicked()
    {
        state.use_hold = !state.use_hold;
    }

    let row3 = row2 + bh + gap;
    if widgets::button(
        ui,
        Rect::from_min_size(pos2(left_x, row3), vec2(col_w, bh)),
        &toggle_label("Auto-Jump", state.auto_jump),
        visuals,
        true,
    )
    .clicked()
    {
        state.auto_jump = !state.auto_jump;
    }
    let sprint_rect = Rect::from_min_size(pos2(right_x, row3), vec2(col_w, bh));
    widgets::slider(ui, sprint_rect, &mut state.sprint_window, visuals);
    widgets::draw_text_centered(
        ui.painter(),
        sprint_rect,
        "Sprint Window: ?",
        visuals.scale + 1,
        TEXT,
        true,
        visuals,
    );

    let row4 = row3 + bh + gap;
    if widgets::button(
        ui,
        Rect::from_min_size(pos2(left_x, row4), vec2(col_w, bh)),
        &toggle_label("Operator Items Tab", state.operator_items_tab),
        visuals,
        true,
    )
    .clicked()
    {
        state.operator_items_tab = !state.operator_items_tab;
    }

    if settings_done(ui, rect, state, visuals) {
        state.back();
    }
}

fn skin_customization(
    ui: &mut Ui,
    rect: Rect,
    state: &mut MenuState,
    visuals: &Visuals,
    panorama: &mut Panorama,
) {
    settings_page(ui, rect, state, visuals, panorama);
    let (left_x, right_x, col_w) = centered_columns(rect);
    let bh = rect.height() * 0.075;
    let gap = rect.height() * 0.018;
    let top = rect.min.y + rect.height() * 0.13;

    let rows: [SkinRow; 4] = [
        ("Cape", "Jacket", |s| s.skin_cape = !s.skin_cape),
        ("Left Sleeve", "Right Sleeve", |s| {
            s.skin_left_sleeve = !s.skin_left_sleeve
        }),
        ("Left Pant Leg", "Right Pant Leg", |s| {
            s.skin_left_pant = !s.skin_left_pant
        }),
        ("Hat", "Main Hand", |s| s.skin_hat = !s.skin_hat),
    ];
    let values = [
        (state.skin_cape, state.skin_jacket),
        (state.skin_left_sleeve, state.skin_right_sleeve),
        (state.skin_left_pant, state.skin_right_pant),
        (state.skin_hat, state.main_hand_right),
    ];
    for (i, ((left, right, toggle), (left_value, right_value))) in
        rows.into_iter().zip(values.into_iter()).enumerate()
    {
        let y = top + (bh + gap) * i as f32;
        let right_text = if i == 3 {
            format!("Main Hand: {}", if right_value { "Right" } else { "Left" })
        } else {
            toggle_label(right, right_value)
        };
        if widgets::button(
            ui,
            Rect::from_min_size(pos2(left_x, y), vec2(col_w, bh)),
            &toggle_label(left, left_value),
            visuals,
            true,
        )
        .clicked()
        {
            toggle(state);
        }
        if widgets::button(
            ui,
            Rect::from_min_size(pos2(right_x, y), vec2(col_w, bh)),
            &right_text,
            visuals,
            true,
        )
        .clicked()
        {
            match i {
                0 => state.skin_jacket = !state.skin_jacket,
                1 => state.skin_right_sleeve = !state.skin_right_sleeve,
                2 => state.skin_right_pant = !state.skin_right_pant,
                _ => state.main_hand_right = !state.main_hand_right,
            }
        }
    }

    if settings_done(ui, rect, state, visuals) {
        state.back();
    }
}

fn online_options(
    ui: &mut Ui,
    rect: Rect,
    state: &mut MenuState,
    visuals: &Visuals,
    panorama: &mut Panorama,
) {
    settings_page(ui, rect, state, visuals, panorama);
    let (left_x, right_x, col_w) = centered_columns(rect);
    let bh = rect.height() * 0.072;
    let top = rect.min.y + rect.height() * 0.13;

    if widgets::button(
        ui,
        Rect::from_min_size(pos2(left_x, top), vec2(col_w, bh)),
        &toggle_label("Realms News & Invites", state.realms_news),
        visuals,
        true,
    )
    .clicked()
    {
        state.realms_news = !state.realms_news;
    }
    if widgets::button(
        ui,
        Rect::from_min_size(pos2(right_x, top), vec2(col_w, bh)),
        &toggle_label("Allow Server Listings", state.allow_server_listings),
        visuals,
        true,
    )
    .clicked()
    {
        state.allow_server_listings = !state.allow_server_listings;
    }

    if settings_done(ui, rect, state, visuals) {
        state.back();
    }
}

fn credits(
    ui: &mut Ui,
    rect: Rect,
    state: &mut MenuState,
    visuals: &Visuals,
    panorama: &mut Panorama,
) {
    settings_page(ui, rect, state, visuals, panorama);
    let col_w = rect.width() * 0.30;
    let bh = rect.height() * 0.075;
    let gap = rect.height() * 0.02;
    let top = rect.min.y + rect.height() * 0.24;
    for (i, label) in ["Credits", "Attribution", "Licenses"].iter().enumerate() {
        widgets::button(
            ui,
            Rect::from_min_size(
                pos2(rect.center().x - col_w / 2.0, top + (bh + gap) * i as f32),
                vec2(col_w, bh),
            ),
            state.tr(label),
            visuals,
            true,
        );
    }

    if settings_done(ui, rect, state, visuals) {
        state.back();
    }
}
fn language(
    ui: &mut Ui,
    rect: Rect,
    state: &mut MenuState,
    visuals: &Visuals,
    panorama: &mut Panorama,
) {
    backdrop(
        ui.painter(),
        rect,
        visuals,
        panorama,
        state.yaw(),
        state.pitch(),
    );
    header(ui.painter(), rect, state, visuals, false);
    footer(ui.painter(), rect, state, visuals, false);

    let search = Rect::from_center_size(
        pos2(rect.center().x, rect.min.y + rect.height() * 0.13),
        vec2(rect.width() * 0.47, visuals.px(20.0)),
    );
    let search_placeholder = state.tr("Search languages...");
    widgets::editable_text_field(
        ui,
        search,
        &mut state.language_search,
        &mut state.language_search_cursor,
        "language-search",
        search_placeholder,
        visuals,
    );
    let query = state.language_search.trim().to_lowercase();
    let filtered: Vec<usize> = LANGUAGES
        .iter()
        .enumerate()
        .filter(|(_, entry)| {
            query.is_empty()
                || entry.name.to_lowercase().contains(&query)
                || entry.native.to_lowercase().contains(&query)
                || entry.code.contains(&query)
        })
        .map(|(index, _)| index)
        .collect();

    let top = rect.min.y + rect.height() * 0.22;
    let bottom = rect.max.y - visuals.px(70.0);
    let left = Rect::from_min_max(
        pos2(rect.min.x + rect.width() * 0.01, top),
        pos2(rect.center().x - rect.width() * 0.01, bottom),
    );
    let right = Rect::from_min_max(
        pos2(rect.center().x + rect.width() * 0.01, top),
        pos2(rect.max.x - rect.width() * 0.01, bottom),
    );
    widgets::list_background(ui.painter(), left, visuals, false);
    widgets::list_background(ui.painter(), right, visuals, false);

    for (panel, title) in [(left, "Available"), (right, "Selected")] {
        let head = Rect::from_min_size(
            pos2(panel.min.x, panel.min.y - visuals.px(20.0)),
            vec2(panel.width(), visuals.px(18.0)),
        );
        visuals.font.draw_centered(
            ui.painter(),
            head,
            state.tr(title),
            visuals.scale + 1,
            TEXT,
            true,
        );
        let underline = Rect::from_min_size(
            pos2(head.center().x - visuals.px(18.0), head.max.y),
            vec2(visuals.px(36.0), visuals.px(1.0)),
        );
        ui.painter()
            .rect_filled(underline, egui::CornerRadius::ZERO, Color32::WHITE);
    }

    let row_h = visuals.px(17.0);
    let step = row_h + visuals.px(2.0);
    let visible = ((left.height() - visuals.px(8.0)) / step).floor().max(1.0) as usize;
    if ui.rect_contains_pointer(left) {
        let delta = ui.input(|input| input.raw_scroll_delta.y);
        state.language_scroll += delta;
    }
    let max_scroll = filtered.len().saturating_sub(visible) as f32 * step;
    state.language_scroll = state.language_scroll.clamp(0.0, max_scroll);
    let first = (state.language_scroll / step).floor() as usize;
    let frac = state.language_scroll - first as f32 * step;
    if filtered.is_empty() {
        widgets::draw_text_centered(
            ui.painter(),
            left,
            "No languages found.",
            visuals.scale,
            DIM,
            true,
            visuals,
        );
    }
    for offset in 0..visible {
        let index = match filtered.get(first + offset) {
            Some(index) => *index,
            None => break,
        };
        let row = Rect::from_min_size(
            pos2(
                left.min.x + visuals.px(4.0),
                left.min.y + visuals.px(4.0) + offset as f32 * step - frac,
            ),
            vec2(left.width() - visuals.px(8.0), row_h),
        );
        let entry = LANGUAGES[index];
        let response = ui.interact(row, ui.id().with(("language-row", index)), Sense::click());
        if response.clicked() {
            state.selected_language = index;
        }
        if index == state.selected_language {
            ui.painter().rect_filled(
                row,
                egui::CornerRadius::ZERO,
                Color32::from_rgba_premultiplied(80, 100, 140, 130),
            );
        }
        widgets::draw_text(
            ui.painter(),
            row.min + vec2(visuals.px(3.0), 0.0),
            entry.name,
            visuals.scale,
            if index == state.selected_language {
                GOLD
            } else {
                TEXT
            },
            true,
            visuals,
        );
        widgets::draw_text(
            ui.painter(),
            row.min + vec2(visuals.px(3.0), visuals.px(9.0)),
            entry.native,
            visuals.scale - 1,
            DIM,
            false,
            visuals,
        );
    }

    let selected = LANGUAGES[state.selected_language.min(LANGUAGES.len() - 1)];
    widgets::draw_text(
        ui.painter(),
        right.min + vec2(visuals.px(12.0), visuals.px(12.0)),
        selected.name,
        visuals.scale + 1,
        TEXT,
        true,
        visuals,
    );
    visuals.font.draw(
        ui.painter(),
        right.min + vec2(visuals.px(12.0), visuals.px(32.0)),
        selected.code,
        visuals.scale,
        DIM,
        true,
    );

    if widgets::button(
        ui,
        Rect::from_center_size(
            pos2(rect.center().x, rect.max.y - visuals.px(34.0)),
            vec2(visuals.px(260.0), visuals.px(24.0)),
        ),
        state.tr("Done"),
        visuals,
        true,
    )
    .clicked()
    {
        state.back();
    }
}
fn accessibility(
    ui: &mut Ui,
    rect: Rect,
    state: &mut MenuState,
    visuals: &Visuals,
    panorama: &mut Panorama,
) {
    full_menu_scaffold(ui, rect, state, visuals, panorama);
    let area = Rect::from_center_size(
        rect.center(),
        vec2(
            (visuals.px(340.0)).min(rect.width() - visuals.px(20.0)),
            (rect.height() - visuals.px(70.0)).max(visuals.px(120.0)),
        ),
    );
    let mut y = area.min.y + visuals.px(16.0);
    let step = visuals.px(36.0);
    settings_row(ui, area, y, "Panorama Scroll Speed", visuals, |ui, r| {
        widgets::slider(ui, r, &mut state.settings.panorama_speed, visuals);
    });
    y += step;
    settings_row(ui, area, y, "High Contrast", visuals, |ui, r| {
        let check = Rect::from_min_size(r.min, vec2(visuals.px(20.0), visuals.px(20.0)));
        if widgets::checkbox(ui, check, state.settings.high_contrast, visuals).clicked() {
            state.settings.high_contrast = !state.settings.high_contrast;
        }
    });
    y += step;
    settings_row(ui, area, y, "Reduced Motion", visuals, |ui, r| {
        let check = Rect::from_min_size(r.min, vec2(visuals.px(20.0), visuals.px(20.0)));
        if widgets::checkbox(ui, check, state.settings.reduced_motion, visuals).clicked() {
            state.settings.reduced_motion = !state.settings.reduced_motion;
        }
    });
    y += step;
    settings_row(ui, area, y, "Text Background", visuals, |ui, r| {
        let check = Rect::from_min_size(r.min, vec2(visuals.px(20.0), visuals.px(20.0)));
        if widgets::checkbox(ui, check, state.settings.text_background, visuals).clicked() {
            state.settings.text_background = !state.settings.text_background;
        }
    });
    if widgets::button(
        ui,
        Rect::from_center_size(
            pos2(area.center().x, area.max.y - visuals.px(14.0)),
            vec2(visuals.px(200.0), visuals.px(20.0)),
        ),
        "Done",
        visuals,
        true,
    )
    .clicked()
    {
        state.back();
    }
}

fn pause(ui: &mut Ui, rect: Rect, state: &mut MenuState, visuals: &Visuals) {
    draw_fake_world(ui.painter(), rect, state.time);
    ui.painter().rect_filled(
        rect,
        egui::CornerRadius::ZERO,
        Color32::from_black_alpha(140),
    );
    let panel = Rect::from_center_size(
        rect.center(),
        vec2(
            (visuals.px(400.0)).min(rect.width() - visuals.px(16.0)),
            (visuals.px(260.0)).min(rect.height() - visuals.px(16.0)),
        ),
    );
    widgets::panel(ui.painter(), panel, visuals, true);
    header(ui.painter(), panel, state, visuals, true);
    visuals.font.draw_centered(
        ui.painter(),
        Rect::from_min_size(panel.min, vec2(panel.width(), visuals.px(40.0)))
            .translate(vec2(0.0, visuals.px(6.0))),
        "Game Paused",
        visuals.scale + 1,
        TEXT,
        true,
    );
    let bw = visuals.px(200.0).min(panel.width() - visuals.px(24.0));
    let bh = visuals.px(20.0);
    let gap = visuals.px(4.0);
    let start = panel.min.y + visuals.px(52.0);
    let buttons = column(panel, bw, bh, gap, start);
    let labels = [
        "Return to Game",
        "Options",
        "Save and Quit to Title",
        "Visual preview",
    ];
    for (r, text) in buttons.into_iter().zip(labels) {
        let enabled = text != "Visual preview";
        let response = widgets::button(ui, r, text, visuals, enabled);
        if response.clicked() {
            match text {
                "Options" => state.go(Screen::Options),
                "Save and Quit to Title" => {
                    state.reset_stack();
                    state.go(Screen::MainMenu);
                }
                _ => {}
            }
        }
    }
}

fn draw_fake_world(painter: &Painter, rect: Rect, time: f32) {
    let sky_top = Color32::from_rgb(86, 139, 190);
    let sky_bottom = Color32::from_rgb(160, 190, 210);
    let rows = 16;
    for i in 0..rows {
        let t = i as f32 / rows as f32;
        let y0 = rect.min.y + rect.height() * t;
        let y1 = rect.min.y + rect.height() * (t + 1.0 / rows as f32);
        let r = (sky_top.r() as f32 * (1.0 - t) + sky_bottom.r() as f32 * t) as u8;
        let g = (sky_top.g() as f32 * (1.0 - t) + sky_bottom.g() as f32 * t) as u8;
        let b = (sky_top.b() as f32 * (1.0 - t) + sky_bottom.b() as f32 * t) as u8;
        painter.rect_filled(
            Rect::from_min_max(pos2(rect.min.x, y0), pos2(rect.max.x, y1)),
            egui::CornerRadius::ZERO,
            Color32::from_rgb(r, g, b),
        );
    }
    let unit = (rect.width() / 32.0).max(8.0);
    let ground_y = rect.min.y + rect.height() * 0.62;
    for col in 0..40 {
        let x = rect.min.x + col as f32 * unit;
        let height = unit * (1.0 + ((col as usize * 7) % 5) as f32 * 0.35);
        painter.rect_filled(
            Rect::from_min_max(pos2(x, ground_y - height), pos2(x + unit, ground_y)),
            egui::CornerRadius::ZERO,
            Color32::from_rgb(72 + (col % 3) * 8, 118 + (col % 4) * 6, 66),
        );
        painter.rect_filled(
            Rect::from_min_max(pos2(x, ground_y), pos2(x + unit, rect.max.y)),
            egui::CornerRadius::ZERO,
            Color32::from_rgb(92, 70, 48),
        );
    }
    let sun_x = rect.min.x + rect.width() * (0.2 + (time * 0.004) % 0.6);
    painter.rect_filled(
        Rect::from_center_size(
            pos2(sun_x, rect.min.y + rect.height() * 0.2),
            vec2(unit, unit),
        ),
        egui::CornerRadius::ZERO,
        Color32::from_rgb(255, 244, 190),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_constants_are_opaque() {
        assert_eq!(TEXT.a(), 255);
        assert_eq!(DIM.a(), 255);
        assert_eq!(GOLD.a(), 255);
    }
}
