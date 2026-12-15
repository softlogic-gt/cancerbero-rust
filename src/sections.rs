/// Every permission a module with [`Permissions::All`] has (`CsgtModule::ALL`).
pub const ALL: &[&str] = &[
    "index", "create", "store", "edit", "update", "destroy", "data", "detail",
];

/// The permissions of a module that is only viewed (`CsgtModule::INDEX`).
pub const INDEX: &[&str] = &["index"];

/// The permissions of a report: view it and run it (`CsgtModule::REPORT`).
pub const REPORT: &[&str] = &["index", "store"];

/// Which permissions a module has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Permissions {
    /// [`ALL`].
    All,
    /// [`INDEX`].
    Index,
    /// [`REPORT`].
    Report,
    /// Exactly these.
    Custom(&'static [&'static str]),
    /// None: the section is a menu header that groups others.
    None,
}

/// Which permission the menu entry of a module links to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuPermission {
    /// The entry's route is `<module>.<permission>`, and the user needs that permission to see it.
    Permission(&'static str),
    /// The module has no menu entry (`0` in PHP).
    None,
}

impl MenuPermission {
    /// The permission name, unless there is no menu entry.
    #[must_use]
    pub const fn name(&self) -> Option<&'static str> {
        match self {
            Self::Permission(name) => Some(name),
            Self::None => None,
        }
    }
}

/// A part of the application: its module, permissions and menu entry (`Csgt\Cancerbero\CsgtModule`).
///
/// Declare the application's sections once, as a constant, and hand them to the [seeders](crate::seed):
///
/// ```
/// use csgt_cancerbero::{Permissions, Section};
///
/// pub const SECTIONS: &[Section] = &[
///     Section::new("Home", "Home", "index", 1000).icon("fa fa-home").permissions(Permissions::Index),
///     Section::new("Catalogs", "", "catalogs", 2000).icon("fa fa-book").permissions(Permissions::None),
///     Section::new("Users", "Catalogs - Users", "catalogs.users", 100).icon("fa fa-users").parent("catalogs"),
/// ];
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Section {
    /// The menu label.
    pub name: &'static str,
    /// The module's description in `modules`.
    pub description: &'static str,
    /// The module's name in `modules`, such as `catalogs.users`.
    pub module: &'static str,
    /// Where the entry goes among its siblings.
    pub menu_order: i32,
    /// CSS classes of the menu icon.
    pub icon: Option<&'static str>,
    /// The module of the header this entry sits under.
    pub parent_module: Option<&'static str>,
    pub permissions: Permissions,
    pub menu_permission: MenuPermission,
}

impl Section {
    /// A section with every permission and a menu entry that links to `index`, at the top level and without an icon.
    #[must_use]
    pub const fn new(name: &'static str, description: &'static str, module: &'static str, menu_order: i32) -> Self {
        Self {
            name,
            description,
            module,
            menu_order,
            icon: None,
            parent_module: None,
            permissions: Permissions::All,
            menu_permission: MenuPermission::Permission("index"),
        }
    }

    #[must_use]
    pub const fn icon(mut self, icon: &'static str) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Put the menu entry under the header whose module is `module`.
    #[must_use]
    pub const fn parent(mut self, module: &'static str) -> Self {
        self.parent_module = Some(module);
        self
    }

    #[must_use]
    pub const fn permissions(mut self, permissions: Permissions) -> Self {
        self.permissions = permissions;
        self
    }

    #[must_use]
    pub const fn menu_permission(mut self, menu_permission: MenuPermission) -> Self {
        self.menu_permission = menu_permission;
        self
    }

    /// The names of the module's permissions, such as `index` and `create`.
    #[must_use]
    pub const fn permission_names(&self) -> &'static [&'static str] {
        match self.permissions {
            Permissions::All => ALL,
            Permissions::Index => INDEX,
            Permissions::Report => REPORT,
            Permissions::Custom(names) => names,
            Permissions::None => &[],
        }
    }

    /// A section without permissions only groups others in the menu: it has no module in `modules`.
    #[must_use]
    pub const fn is_header(&self) -> bool {
        self.permission_names().is_empty()
    }

    /// `<module>.<permission>` for each permission: the rows of `module_permissions`.
    #[must_use]
    pub fn module_permissions(&self) -> Vec<String> {
        self.permission_names()
            .iter()
            .map(|permission| format!("{}.{permission}", self.module))
            .collect()
    }

    /// The route of the menu entry: `<module>.<menu permission>`, or just the module for a header.
    /// `None` when the section has no menu entry.
    #[must_use]
    pub fn menu_route(&self) -> Option<String> {
        let permission = self.menu_permission.name()?;

        Some(if self.is_header() {
            self.module.to_owned()
        } else {
            format!("{}.{permission}", self.module)
        })
    }
}
