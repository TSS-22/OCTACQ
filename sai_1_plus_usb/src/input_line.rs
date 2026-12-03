//! USB Audio Class 2.0 - audio dual input line
//! 
//! Input lines (device to host) in one audio function, the MICROPHONE (0x03) category.
//! 
//! 
//! 

const CLOCK_SOURCE_ID: u8 = 0x01;
const IN_INPUT_TERMINAL_ID: u8 = 0x02; // line-in jack, audio enters here
const IN_OUTPUT_TERMINAL_ID: u8 = 0x03; // USB streaming terminal toward the host