use std::{
    fs::{File, OpenOptions},
    io::{self, Write},
};

pub fn get_stdout(args: &mut Vec<String>) -> io::Result<Box<dyn Write>> {
    redirect(
        args,
        vec![">", "1>", "1>>", ">>"],
        vec![">>", "1>>"],
        IoWriterTypes::Stdout,
    )
}

pub fn get_stderr(args: &mut Vec<String>) -> io::Result<Box<dyn Write>> {
    redirect(args, vec!["2>", "2>>"], vec!["2>>"], IoWriterTypes::Stderr)
}

enum IoWriterTypes {
    Stdout,
    Stderr,
}

fn redirect(
    args: &mut Vec<String>,
    redirect_indicators: Vec<&str>,
    append_indicators: Vec<&str>,
    io_writer: IoWriterTypes,
) -> io::Result<Box<dyn Write>> {
    match args
        .iter()
        .position(|arg| redirect_indicators.contains(&arg.as_str()))
    {
        Some(index) => {
            let Some(file_name) = args.get(index + 1).cloned() else {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "wind: expected file name",
                ));
            };

            let indicator = args[index].clone();
            args.drain(index..=index + 1);
            if append_indicators.contains(&indicator.as_str()) {
                Ok(Box::new(
                    OpenOptions::new()
                        .append(true)
                        .create(true)
                        .open(file_name)?,
                ))
            } else {
                Ok(Box::new(File::create(file_name)?))
            }
        }
        None => Ok(match io_writer {
            IoWriterTypes::Stdout => Box::new(io::stdout()),
            IoWriterTypes::Stderr => Box::new(io::stderr()),
        }),
    }
}
