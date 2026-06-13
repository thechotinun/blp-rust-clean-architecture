use std::sync::OnceLock;

static CONFIG: OnceLock<Config> = OnceLock::new();

#[derive(Debug, Clone)]
pub struct Config {
    pub name: String,
    pub version: String,
    pub mode: String,
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub external_services: ExternalServicesConfig,
    pub jwt: JwtConfig,
    pub per_page: usize,
}

#[derive(Debug, Clone)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub api_prefix: String,
}

#[derive(Debug, Clone)]
pub struct DatabaseConfig {
    pub url: String,
}

#[derive(Debug, Clone)]
pub struct ExternalServicesConfig {
    pub auth_service_url: String,
}

#[derive(Debug, Clone)]
pub struct JwtConfig {
    pub public_key: String,
}

impl Config {
    /// Load configuration from environment variables
    pub fn from_env() -> Self {
        // Load .env file
        dotenvy::dotenv().ok();

        let mode = env_var("APP_ENV").unwrap_or_else(|| "development".to_string());

        let config = Self {
            name: env_var("APP_NAME").unwrap_or_else(|| "morroc-wallet-service".to_string()),
            version: env_var("APP_VERSION").unwrap_or_else(|| "0.1.0".to_string()),
            mode,

            server: ServerConfig {
                host: env_var("SERVER_HOST").unwrap_or_else(|| "0.0.0.0".to_string()),
                port: env_var("SERVER_PORT")
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(3001),
                api_prefix: env_var("API_PREFIX").unwrap_or_else(|| "/api/v1".to_string()),
            },

            database: DatabaseConfig {
                url: env_var("DATABASE_URL").expect("DATABASE_URL must be set in .env file"),
            },

            external_services: ExternalServicesConfig {
                auth_service_url: env_var("AUTH_SERVICE_URL")
                    .unwrap_or_else(|| "http://localhost:3100".to_string()),
            },

            jwt: JwtConfig {
                public_key: env_var("JWT_PUBLIC_KEY").unwrap_or_default(),
            },

            per_page: env_var("PER_PAGE")
                .and_then(|s| s.parse().ok())
                .unwrap_or(10),
        };

        tracing::info!("Configuration loaded successfully");
        tracing::debug!("App Name: {}", config.name);
        tracing::debug!("Version: {}", config.version);
        tracing::debug!("Mode: {}", config.mode);
        tracing::debug!("Server: {}:{}", config.server.host, config.server.port);
        tracing::debug!("API Prefix: {}", config.server.api_prefix);
        tracing::debug!("Per Page: {}", config.per_page);

        config
    }

    /// Get global configuration instance (singleton pattern)
    pub fn global() -> &'static Config {
        CONFIG.get_or_init(Self::from_env)
    }

    /// Check if running in production mode
    pub fn is_production(&self) -> bool {
        self.mode == "production"
    }

    /// Check if running in development mode
    pub fn is_development(&self) -> bool {
        self.mode == "development"
    }

    /// Check if running in test mode
    pub fn is_test(&self) -> bool {
        self.mode == "test"
    }

    /// Get server address as string
    pub fn server_address(&self) -> String {
        format!("{}:{}", self.server.host, self.server.port)
    }
}

/// Helper function to get environment variable
fn env_var(key: &str) -> Option<String> {
    std::env::var(key).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_loading() {
        dotenvy::dotenv().ok();
        let config = Config::from_env();

        assert!(!config.name.is_empty());
        assert!(!config.version.is_empty());
        assert!(config.server.port > 0);
        assert!(!config.server.api_prefix.is_empty());
    }

    #[test]
    fn test_server_address() {
        dotenvy::dotenv().ok();
        let config = Config::from_env();
        let address = config.server_address();

        assert!(address.contains(':'));
    }

    #[test]
    fn test_mode_checks() {
        dotenvy::dotenv().ok();
        let config = Config::from_env();

        // At least one should be true
        assert!(config.is_development() || config.is_production() || config.is_test());
    }

    #[test]
    fn test_api_prefix() {
        dotenvy::dotenv().ok();
        let config = Config::from_env();

        assert!(config.server.api_prefix.starts_with('/'));
    }
}
