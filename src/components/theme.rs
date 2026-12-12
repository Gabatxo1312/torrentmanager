/// All bootstrap theme variant
#[derive(Debug, Clone)]
pub enum BootstrapVariant {
    Warning,
    Success,
    Danger,
    Info,
    Dark,
    Light,
}

impl std::fmt::Display for BootstrapVariant {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value: &'static str = match self {
            Self::Warning => "warning",
            Self::Danger => "danger",
            Self::Success => "success",
            Self::Info => "info",
            Self::Light => "light",
            Self::Dark => "dark",
        };

        write!(f, "{}", value)
    }
}

#[cfg(test)]
mod tests {
    use crate::components::theme::BootstrapVariant;

    #[test]
    fn display_value() {
        let values = vec![
            (BootstrapVariant::Warning, "warning"),
            (BootstrapVariant::Success, "success"),
            (BootstrapVariant::Info, "info"),
            (BootstrapVariant::Dark, "dark"),
            (BootstrapVariant::Danger, "danger"),
            (BootstrapVariant::Light, "light"),
        ];

        for (key, value) in values {
            assert_eq!(key.to_string(), value.to_string());
        }
    }
}
