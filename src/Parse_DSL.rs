use std::any::Any;

enum Atom {
    Sequence,
    Number,
    String,
    KeyValue,
    Empty,
    Tupple,
    None
}

enum Expression {
    One,
    Many,
    Empty
}

