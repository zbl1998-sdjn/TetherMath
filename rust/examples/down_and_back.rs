//! A 50 kg robot goes down a ramp. How much pull is left for the cable on the way back?
//! cargo run --example down_and_back
use tethermath::{pull_left_on_return, pull_left_on_slope};

fn main() {
    let (pull_n, robot_kg) = (163.0, 50.0);
    println!("Ramp   Going down   Coming back");
    for degrees in [0.0, 5.0, 10.0, 15.0, 18.0, 20.0] {
        let down = pull_left_on_slope(pull_n, robot_kg, -degrees);
        let back = pull_left_on_return(pull_n, robot_kg, -degrees);
        println!("{degrees:>3}°   {down:>8.0} N   {back:>9.0} N");
    }
}
