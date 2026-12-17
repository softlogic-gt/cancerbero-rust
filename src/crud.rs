//! `csgt_crud::Permissions` answered from the roles of the logged-in user.

use std::marker::PhantomData;

use async_trait::async_trait;
use csgt_crud::CrudPermissions;
use laravel::auth::Authenticatable;
use laravel::http::Request;

use crate::Cancerbero;

/// What a CRUD screen shows and allows, from the user's roles: `<module>.create`, `<module>.update` and
/// `<module>.destroy`, and everything for the [god role](Cancerbero::god_role). A guest gets nothing.
///
/// Bind it after `CrudServiceProvider`, with the application's user type:
///
/// ```ignore
/// app.singleton_as(async |_| Ok(Arc::new(CancerberoPermissions::<User>::new()) as Arc<dyn Permissions>));
/// ```
pub struct CancerberoPermissions<U> {
    user: PhantomData<fn() -> U>,
}

impl<U> CancerberoPermissions<U> {
    #[must_use]
    pub const fn new() -> Self {
        Self { user: PhantomData }
    }
}

impl<U> Default for CancerberoPermissions<U> {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl<U: Authenticatable> csgt_crud::Permissions for CancerberoPermissions<U> {
    async fn crud(&self, request: &Request, module: &str) -> laravel::Result<CrudPermissions> {
        if Cancerbero::<U>::is_god(request).await? {
            return Ok(CrudPermissions::ALL);
        }
        let own = Cancerbero::<U>::crud_permissions(request, module).await?;

        Ok(CrudPermissions {
            create: own.create,
            update: own.update,
            destroy: own.destroy,
        })
    }
}
