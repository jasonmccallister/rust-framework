//! The `cache:clear` and `cache:prune` commands.

#[cfg(feature = "builtin-commands")]
use super::CacheManager;
#[cfg(feature = "builtin-commands")]
use crate::Result;
#[cfg(feature = "builtin-commands")]
use crate::console::{Console, clap};
#[cfg(feature = "builtin-commands")]
use crate::container::Inject;
use crate::container::Registrar;
use crate::foundation::ServiceProvider;

pub(crate) struct CacheServiceProvider;

impl ServiceProvider for CacheServiceProvider {
    #[cfg_attr(not(feature = "builtin-commands"), allow(unused_variables))]
    fn register(&self, app: &mut Registrar) {
        #[cfg(feature = "builtin-commands")]
        app.commands().add::<Clear>().add::<Prune>();
    }
}

#[cfg(feature = "builtin-commands")]
/// Clear the application cache.
#[derive(clap::Parser)]
#[command(name = "cache:clear")]
struct Clear {
    /// The cache store to clear.
    store: Option<String>,
}

#[cfg(feature = "builtin-commands")]
#[crate::console::command]
impl Clear {
    async fn handle(self, cache: Inject<CacheManager>, console: &mut Console) -> Result<()> {
        let store = cache.store(self.store.as_deref().unwrap_or(cache.default_store_name()))?;
        store.flush().await?;

        if matches!(
            crate::config().cache.stores.get(store.name()),
            Some(crate::config::cache::StoreConfig::Memory)
        ) {
            console.warn(format!(
                "Cache store `{}` only reaches this process, so other processes keep their entries.",
                store.name()
            ));
        }
        console.success(format!("Cache store `{}` cleared.", store.name()));
        Ok(())
    }
}

#[cfg(feature = "builtin-commands")]
/// Prune expired cache entries.
#[derive(clap::Parser)]
#[command(name = "cache:prune")]
struct Prune {
    /// The cache store to prune.
    store: Option<String>,
}

#[cfg(feature = "builtin-commands")]
#[crate::console::command]
impl Prune {
    async fn handle(self, cache: Inject<CacheManager>, console: &mut Console) -> Result<()> {
        let store = cache.store(self.store.as_deref().unwrap_or(cache.default_store_name()))?;
        if !store.prune().await? {
            console.info(format!(
                "Cache store `{}` expires its entries itself, so there's nothing to prune.",
                store.name()
            ));
            return Ok(());
        }

        console.success(format!("Expired entries pruned from cache store `{}`.", store.name()));
        Ok(())
    }
}
