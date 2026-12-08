use godot::prelude::*;
use godot::classes::Node2D;
use godot::classes::INode2D;

struct MyExtension;

#[gdextension]
unsafe impl ExtensionLibrary for MyExtension {}


/*
Create a RustNode2D class inheriting from godot's Node2D class.
*/
#[derive(GodotClass)]
#[class(base=Node2D)]
struct RustNode2D {
    #[export]
    speed: f32,
    #[export]
    angular_speed: f32,

    // Define the "mother" class by composition
    base: Base<Node2D>
}

/*
Implement methods for the RustNode2D class.
*/
#[godot_api]
impl INode2D for RustNode2D {

    // Override the init method (constructor)
    fn init(base: Base<Node2D>) -> Self {
        Self { 
            speed: 0f32,
            angular_speed: 0f32,
            base
        }
    }

    // Define the godot ready function (called when the object is activated)
    fn ready(&mut self) {
        
    }

    // Define the godot process function (called each frame)
    fn physics_process(&mut self, delta: f64) {
        
    }
}