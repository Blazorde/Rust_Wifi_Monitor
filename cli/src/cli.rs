use std::time::Duration;

use clap::{Args, Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(
    name = "wifi-audit",
    version,
    about = "Audit Wi-Fi passif avec une carte ESP32"
)]
pub struct Cli {
    #[command(flatten)]
    pub connection: Connection,

    #[arg(
        short,
        long,
        global = true,
        help = "Affiche aussi les journaux de la carte"
    )]
    pub verbose: bool,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Args)]
pub struct Connection {
    #[arg(
        long,
        global = true,
        help = "Port série de la carte (ex. /dev/cu.usbserial-0001), \
                détecté si absent"
    )]
    pub port: Option<String>,

    #[arg(
        long,
        global = true,
        default_value_t = 115_200,
        help = "Vitesse du port série en bauds"
    )]
    pub baud: u32,

    #[arg(
        long,
        global = true,
        default_value = "5",
        value_parser = parse_seconds,
        help = "Délai d'attente de la réponse, en secondes"
    )]
    pub timeout: Duration,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    #[command(subcommand, about = "Informations sur la carte")]
    Device(DeviceCommand),
}

#[derive(Debug, Subcommand)]
pub enum DeviceCommand {
    #[command(about = "Identifie la carte et sa version de firmware")]
    Info,
}

fn parse_seconds(value: &str) -> Result<Duration, String> {
    let seconds: f64 = value
        .parse()
        .map_err(|_| format!("« {value} » n'est pas un nombre"))?;
    if !(0.1..=60.0).contains(&seconds) {
        return Err("choisis une valeur entre 0.1 et 60".into());
    }
    Ok(Duration::from_secs_f64(seconds))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_line_is_well_formed() {
        use clap::CommandFactory;
        Cli::command().debug_assert();
    }

    #[test]
    fn device_info_parses_with_defaults() {
        let cli = Cli::try_parse_from(["wifi-audit", "device", "info"]);
        let cli = cli.unwrap();
        assert!(matches!(cli.command, Command::Device(DeviceCommand::Info)));
        assert_eq!(cli.connection.baud, 115_200);
        assert_eq!(cli.connection.timeout, Duration::from_secs(5));
    }

    #[test]
    fn options_are_accepted_after_the_subcommand() {
        let args = ["wifi-audit", "device", "info", "--port", "/dev/x"];
        let cli = Cli::try_parse_from(args).unwrap();
        assert_eq!(cli.connection.port.as_deref(), Some("/dev/x"));
    }

    #[test]
    fn timeout_out_of_range_is_refused() {
        assert!(parse_seconds("0").is_err());
        assert!(parse_seconds("abc").is_err());
        assert_eq!(parse_seconds("1.5"), Ok(Duration::from_millis(1500)));
    }
}
