use chrono::{Datelike, Local};
use rand::Rng;
use std::io::Write;
use std::time::Duration;
use std::{io, thread};

const WIDTH: i32 = 76;
const HEIGHT: i32 = 22;
const GLYPH_H: i32 = 6;

const FR_MONTHS: [&str; 12] = [
    "Janvier", "Février", "Mars", "Avril", "Mai", "Juin", "Juillet", "Août",
    "Septembre", "Octobre", "Novembre", "Décembre",
];

const COLORS: [u32; 6] = [31, 32, 33, 34, 35, 36];
const CONFETTI_CHARS: [char; 5] = ['*', '.', 'o', '+', 'x'];
const DAY_COLOR: u32 = 33;
const MONTH_COLOR: u32 = 36;

fn clear_screen() {
    print!("\x1B[2J\x1B[H");
}

fn move_cursor(x: i32, y: i32) {
    print!("\x1B[{};{}H", y, x);
}

fn colored(text: &str, color: u32) -> String {
    format!("\x1B[{}m{}\x1B[0m", color, text)
}

fn glyph(c: char) -> [&'static str; 6] {
    match c {
        '0' => ["     ", " ### ", "#   #", "#   #", "#   #", " ### "],
        '1' => ["     ", "  #  ", " ##  ", "  #  ", "  #  ", "#####"],
        '2' => ["     ", " ### ", "#   #", "   # ", "  #  ", "#####"],
        '3' => ["     ", "#### ", "    #", " ### ", "    #", "#### "],
        '4' => ["     ", "#   #", "#   #", "#####", "    #", "    #"],
        '5' => ["     ", "#####", "#    ", "#### ", "    #", "#### "],
        '6' => ["     ", " ### ", "#    ", "#### ", "#   #", " ### "],
        '7' => ["     ", "#####", "   # ", "  #  ", " #   ", " #   "],
        '8' => ["     ", " ### ", "#   #", " ### ", "#   #", " ### "],
        '9' => ["     ", " ### ", "#   #", " ####", "    #", " ### "],
        'A' => ["     ", " ### ", "#   #", "#####", "#   #", "#   #"],
        'B' => ["     ", "#### ", "#   #", "#### ", "#   #", "#### "],
        'C' => ["     ", " ####", "#    ", "#    ", "#    ", " ####"],
        'D' => ["     ", "#### ", "#   #", "#   #", "#   #", "#### "],
        'E' => ["     ", "#####", "#    ", "#### ", "#    ", "#####"],
        'É' => ["   / ", "#####", "#    ", "#### ", "#    ", "#####"],
        'F' => ["     ", "#####", "#    ", "#### ", "#    ", "#    "],
        'I' => ["     ", "#####", "  #  ", "  #  ", "  #  ", "#####"],
        'J' => ["     ", "#####", "   # ", "   # ", "#  # ", " ##  "],
        'L' => ["     ", "#    ", "#    ", "#    ", "#    ", "#####"],
        'M' => ["     ", "#   #", "## ##", "# # #", "#   #", "#   #"],
        'N' => ["     ", "#   #", "##  #", "# # #", "#  ##", "#   #"],
        'O' => ["     ", " ### ", "#   #", "#   #", "#   #", " ### "],
        'Û' => ["  ^  ", "#   #", "#   #", "#   #", "#   #", " ### "],
        'P' => ["     ", "#### ", "#   #", "#### ", "#    ", "#    "],
        'R' => ["     ", "#### ", "#   #", "#### ", "# #  ", "#  # "],
        'S' => ["     ", " ####", "#    ", " ### ", "    #", "#### "],
        'T' => ["     ", "#####", "  #  ", "  #  ", "  #  ", "  #  "],
        'U' => ["     ", "#   #", "#   #", "#   #", "#   #", " ### "],
        'V' => ["     ", "#   #", "#   #", "#   #", " # # ", "  #  "],
        _ => ["     ", "     ", "     ", "     ", "     ", "     "],
    }
}

fn big_lines(text: &str) -> [String; 6] {
    let chars: Vec<char> = text.chars().collect();
    let mut lines: [String; 6] = [
        String::new(),
        String::new(),
        String::new(),
        String::new(),
        String::new(),
        String::new(),
    ];

    for row in 0..6usize {
        for (i, ch) in chars.iter().enumerate() {
            let g = glyph(*ch);
            lines[row].push_str(g[row]);
            if i + 1 < chars.len() {
                lines[row].push(' ');
            }
        }
    }
    lines
}

fn date_parts() -> (String, String) {
    let today = Local::now();
    let day = today.day();
    let month = FR_MONTHS[(today.month() - 1) as usize];
    let day_str = day.to_string();
    let month_str = month.to_uppercase();
    (day_str, month_str)
}

fn draw_date_banner(day: &str, month: &str) {
    let day_lines = big_lines(day);
    let month_lines = big_lines(month);
    let day_w = day_lines[0].chars().count() as i32;
    let month_w = month_lines[0].chars().count() as i32;
    let total_h = GLYPH_H * 2 + 1;
    let start_y = ((HEIGHT - total_h) / 2).max(1);
    let day_x = ((WIDTH - day_w) / 2).max(1);
    let month_x = ((WIDTH - month_w) / 2).max(1);

    for (i, line) in day_lines.iter().enumerate() {
        move_cursor(day_x, start_y + i as i32);
        print!("{}", colored(line, DAY_COLOR));
    }
    for (i, line) in month_lines.iter().enumerate() {
        move_cursor(month_x, start_y + GLYPH_H + 1 + i as i32);
        print!("{}", colored(line, MONTH_COLOR));
    }
}

fn firework(rng: &mut impl Rng, day: &str, month: &str) {
    let cx = rng.gen_range(10..WIDTH - 10);
    let cy = rng.gen_range(4..HEIGHT - 4);
    let color = COLORS[rng.gen_range(0..COLORS.len())];
    let points = [
        (-1, -1), (0, -1), (1, -1),
        (-1, 0), (1, 0),
        (-1, 1), (0, 1), (1, 1),
    ];

    for radius in 1..=6 {
        clear_screen();
        draw_date_banner(day, month);
        for (dx, dy) in points {
            let x = cx + dx * radius;
            let y = cy + dy * (radius / 2).max(1);
            move_cursor(x, y);
            print!("{}", colored("*", color));
        }
        io::stdout().flush().unwrap();
        thread::sleep(Duration::from_millis(70));
    }
}

fn confetti_rain(rng: &mut impl Rng, day: &str, month: &str) {
    let count = 70;
    let frames = HEIGHT + 20;
    let pieces: Vec<(i32, u32, char, i32)> = (0..count)
        .map(|_| {
            (
                rng.gen_range(1..WIDTH),
                COLORS[rng.gen_range(0..COLORS.len())],
                CONFETTI_CHARS[rng.gen_range(0..CONFETTI_CHARS.len())],
                rng.gen_range(0..HEIGHT + 10),
            )
        })
        .collect();

    for frame in 0..frames {
        clear_screen();
        draw_date_banner(day, month);
        for (col, color, ch, start) in &pieces {
            let row = frame + start;
            if row < HEIGHT {
                move_cursor(*col, row + 1);
                print!("{}", colored(&ch.to_string(), *color));
            }
        }
        io::stdout().flush().unwrap();
        thread::sleep(Duration::from_millis(60));
    }
}

fn main() {
    let mut rng = rand::thread_rng();
    let (day, month) = date_parts();

    print!("\x1B[?25l");

    for _ in 0..6 {
        firework(&mut rng, &day, &month);
    }
    confetti_rain(&mut rng, &day, &month);

    clear_screen();
    draw_date_banner(&day, &month);
    println!();

    print!("\x1B[?25h");
    io::stdout().flush().unwrap();
}
