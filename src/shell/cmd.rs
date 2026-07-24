pub mod cmd {
    #[derive(Clone)]
    pub struct CommandStruct {
        pub args: Vec<String>,
        pub stdout: Redirect,
    }

    #[derive(PartialEq, Clone)]
    pub enum Redirect {
        Truncate(String), // >
        Append(String),   // >>
        Console,
    }
}
