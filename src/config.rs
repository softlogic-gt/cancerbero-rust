use laravel::config::Section;

/// Settings of the package, read from the environment.
#[derive(Debug, Clone, Section)]
pub struct CancerberoConfig {
    /// The role that [`is_god`](crate::is_god) looks for (`backdoor_role` in the PHP package).
    #[env("CANCERBERO_GOD_ROLE", default = 1)]
    pub god_role: u64,

    /// The part of a handler's path that the permission name leaves out.
    #[env("CANCERBERO_HANDLER_PREFIX", default = "app::http::handlers::")]
    pub handler_prefix: String,
}

/// The initial god user, read from the environment (`csgt:god` writes these into `.env`).
///
/// It has no `Debug` derive on purpose: the password is plain text.
#[derive(Clone, Section)]
pub struct GodConfig {
    /// Whether the god user can log in. When false the seeder makes the user inactive.
    #[env("CSGT_GOD_ENABLED", default = true)]
    pub enabled: bool,

    /// The god user's login. Default: `sl@<project>.com.gt`, see [`email`](Self::email).
    #[env("CSGT_GOD_EMAIL")]
    pub email: Option<String>,

    /// The god user's password in plain text; the seeder stores its hash.
    #[env("CSGT_GOD_PASSWORD")]
    pub password: Option<String>,
}

impl GodConfig {
    /// The configured login, or `sl@<project>.com.gt` with the slug of `APP_NAME`.
    #[must_use]
    pub fn email(&self) -> String {
        self.email
            .clone()
            .filter(|email| !email.is_empty())
            .unwrap_or_else(|| default_email(&project_slug(&laravel::config().app.name)))
    }
}

impl std::fmt::Debug for GodConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GodConfig")
            .field("enabled", &self.enabled)
            .field("email", &self.email)
            .field("password", &self.password.as_ref().map(|_| "<hidden>"))
            .finish()
    }
}

/// The default god login for a project slug.
pub(crate) fn default_email(project: &str) -> String {
    format!("sl@{project}.com.gt")
}

/// The project name as it goes in the god email: lowercase, spaces as `-`.
pub(crate) fn project_slug(app_name: &str) -> String {
    use laravel::prelude::Str;

    app_name.slug()
}
