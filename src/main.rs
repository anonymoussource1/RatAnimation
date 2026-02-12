use core::fmt;

use egui::{Color32, Frame, Rect, Stroke, Ui, Vec2, Pos2, epaint::PathStroke, pos2, vec2};
use emath::RectTransform;
use rand::RngExt;

#[derive(Debug, PartialEq)]
enum Room {
	One,
	Two,
	Three,
	Exit
}

struct Maze {
	rooms: Vec<Room>,
	times: Vec<f64>,
}

fn main() -> eframe::Result {
	let maze = Maze::generate();
	let mut rooms_as_string = String::new();

	for room in maze.rooms.iter() {
		rooms_as_string.push_str(&format!("{}", room));
		if room != maze.rooms.last().unwrap() {
			rooms_as_string.push_str(" -> ");
		}
	}

	println!("{:?}", maze.rooms);
	println!("{:?}", maze.times);
	let max = (maze.times.clone().into_iter().map(|e| e as usize).max().unwrap_or(0) + maze.times.len()) as f64;
	let mut curr_index = 0;

    let options = eframe::NativeOptions::default();
    eframe::run_simple_native("Cool Rat Animation", options, move |ctx, _frame| {
        egui::CentralPanel::default().show(ctx, |ui| {
			let time = ui.input(|i| i.time);
            ui.heading("Cool Rat Animation");
			ui.label(format!("Room: {}", match maze.rooms.get(curr_index).unwrap() {
				Room::One => "One",
				Room::Two => "Two",
				Room::Three => "Three",
				Room::Exit => "Exit!",
			}));
			ui.label(format!("Minutes: {:.2}", (time / std::f64::consts::PI).min(max)));
			ui.label(format!("Path: {}", rooms_as_string));
			
			Frame::canvas(ui.style()).show(ui, |ui| {
				ui.ctx().request_repaint();
				let (_id, rect) = ui.allocate_space(vec2(ui.available_width(), ui.available_height()));
				let to_screen = emath::RectTransform::from_to(Rect::from_x_y_ranges(0.0..=450.0, 0.0..=250.0), rect);
				
				let curr_room = maze.rooms.get(curr_index);
				let curr_time = maze.times.get(curr_index).unwrap_or(&0.0) + curr_index as f64;
				let target_room = maze.rooms.get(curr_index + 1);

				draw_maze(ui, to_screen);


				if let Some(curr_room) = curr_room {
					if let Some(target_room) = target_room {
						let normalized_time = if curr_index == 0 {
							time
						} else {
							time - (maze.times.get(curr_index - 1).unwrap() + curr_index as f64) * std::f64::consts::PI 
						};

						if time < std::f64::consts::PI * curr_time {
							let circle_pos = curr_room.center() + get_circle_velocity(normalized_time);

							draw_mouse(circle_pos, ui, to_screen);
						} else {
							let line_pos = curr_room.center() + get_line_velocity(curr_room.center(), target_room.center(), time - std::f64::consts::PI * curr_time);

							if time >= std::f64::consts::PI * (curr_time + 1.0) {
								curr_index += 1;
							}

							draw_mouse(line_pos, ui, to_screen);
						}
					} else {
						let bounce_pos = Room::Exit.center() + get_jump_velocity(time);

						draw_mouse(bounce_pos, ui, to_screen);
					}
				}
			});
        });
    })
}

impl Room {
	fn center(&self) -> Pos2 {
		let room_one_center = pos2(200.0, 185.0);
		let room_two_center = pos2(325.0, 185.0);
		let room_three_center = pos2(325.0, 60.0);
		let room_four_center = pos2(75.0, 185.0);

		match self {
			Room::One => room_one_center,
			Room::Two => room_two_center,
			Room::Three => room_three_center,
			Room::Exit => room_four_center,
		}
	}
}

impl Maze {
	fn generate() -> Self {
		let mut rng = rand::rng();
		let mut rooms = vec![Room::Two];
		let mut times = vec![];
		loop {
			let last = *times.last().unwrap_or(&0.0);
			match rooms.last().unwrap() {
				Room::One => if rng.random_bool(0.333) {
					times.push(last + 2.0);
					rooms.push(Room::Exit);
					break;
				} else {
					times.push(last + 5.0);
					rooms.push(Room::Two)
				},
				Room::Two => if rng.random_bool(0.5) {
					times.push(last);
					rooms.push(Room::One);
				} else {
					times.push(last);
					rooms.push(Room::Three);
				},
				Room::Three => {
					times.push(last + 3.0);
					rooms.push(Room::Two);
				},
				Room::Exit => unreachable!(),
			};
		}

		Self {
			times,
			rooms
		}
	}
}

impl fmt::Display for Room {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		let string = match self {
			Room::One => "One",
			Room::Two => "Two",
			Room::Three => "Three",
			Room::Exit => "Four",
		};
		write!(f, "{}", string)
    }
}

fn draw_mouse(pos: Pos2, ui: &mut Ui, scalar: RectTransform) {
	let x = pos.x;
	let y = pos.y;

	let painter = ui.painter();
	painter.circle(scalar * pos, scalar.scale().y * 5.0, Color32::from_rgb(100, 100, 100), Stroke::NONE);
	painter.circle(scalar * pos2(x, y - 6.0), scalar.scale().y * 4.5, Color32::from_rgb(100, 100, 100), Stroke::NONE);
	painter.circle(scalar * pos2(x, y - 10.0), scalar.scale().y * 2.0, Color32::from_rgb(200, 150, 150), Stroke::NONE);
	painter.circle(scalar * pos2(x - 2.0, y - 8.0), scalar.scale().y * 0.5, Color32::from_rgb(25, 25, 25), Stroke::NONE);
	painter.circle(scalar * pos2(x + 2.0, y - 8.0), scalar.scale().y * 0.5, Color32::from_rgb(25, 25, 25), Stroke::NONE);

	let tail_points = (0..=100).map(|i| {
		let offset = 0.5 * 0.5 * 0.5;
		let t = i as f64 / 100.0 - 0.5;
		let h = -0.5 * t * t;

		scalar * pos2(x + i as f32 * (5.0 / 100.0), y + 5.0 + (h as f32 + offset) * 30.0)
	}).collect();
	painter.line(tail_points, PathStroke::new(scalar.scale().y * 1.0, Color32::from_rgb(100, 100, 100)));
}

fn draw_maze(ui: &mut Ui, scalar: RectTransform) {
	let painter = ui.painter();
	painter.rect_filled(scalar.transform_rect(Rect::from_x_y_ranges(25.0..=125.0, 135.0..=235.0)), 5.0, Color32::from_rgb(150, 150, 150));
	painter.rect_filled(scalar.transform_rect(Rect::from_x_y_ranges(150.0..=250.0, 135.0..=235.0)), 5.0, Color32::from_rgb(150, 150, 150));
	painter.rect_filled(scalar.transform_rect(Rect::from_x_y_ranges(275.0..=375.0, 135.0..=235.0)), 5.0, Color32::from_rgb(150, 150, 150));
	painter.rect_filled(scalar.transform_rect(Rect::from_x_y_ranges(275.0..=375.0, 5.0..=115.0)), 5.0, Color32::from_rgb(150, 150, 150));

	painter.rect_filled(scalar.transform_rect(Rect::from_x_y_ranges(125.0..=150.0, 160.0..=215.0)), 0.0, Color32::from_rgb(150, 150, 150));
	painter.rect_filled(scalar.transform_rect(Rect::from_x_y_ranges(250.0..=275.0, 160.0..=215.0)), 0.0, Color32::from_rgb(150, 150, 150));
	painter.rect_filled(scalar.transform_rect(Rect::from_x_y_ranges(300.0..=350.0, 115.0..=135.0)), 0.0, Color32::from_rgb(150, 150, 150));
}

fn get_circle_velocity(time: f64) -> Vec2 {
	let dx = ((time * 2.0).cos() * time.sin()) as f32 * 25.0;
	let dy = ((time * 2.0).sin() * time.sin()) as f32 * 25.0;

	vec2(dx, dy)
}

fn get_line_velocity(start: Pos2, end: Pos2, time: f64) -> Vec2 {
	let dist = end - start;

	dist * (time * 0.5).sin() as f32
}

fn get_jump_velocity(time: f64) -> Vec2 {
	vec2(0.0, -((time * 3.0).sin() * (time * 3.0).sin() * 15.0) as f32)
}
