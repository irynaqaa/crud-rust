mod entity {
    use std::fmt;
    use std::error::Error;

    #[derive(Debug)]
    pub struct Entity {
        id: i32,
        name: String,
    }

    impl Entity {
        pub fn new(id: i32, name: String) -> Self {
            Entity { id, name }
        }

        pub fn create(&self) -> Result<(), Box<dyn Error>> {
            // Database insertion logic here
            Ok(())
        }

        pub fn read(id: i32) -> Result<Self, Box<dyn Error>> {
            // Database retrieval logic here
            Ok(Entity { id, name: String::new() }) // Placeholder
        }

        pub fn update(&mut self, new_name: &str) -> Result<(), Box<dyn Error>> {
            self.name = new_name.to_string();
            // Database update logic here
            Ok(())
        }

        pub fn remove(&self) -> Result<(), Box<dyn Error>> {
            // Database deletion logic here
            Ok(())
        }

        pub fn output_table(&self) -> String {
            format!("ID: {}, Name: {}", self.id, self.name)
        }
    }
}