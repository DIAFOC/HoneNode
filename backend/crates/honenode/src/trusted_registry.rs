//! Curated index of images the agent can actually run under the current model:
//! the four fixed templates plus non-root generic containers. This is
//! documentation, not authorization: provisioning still validates every image
//! against the live root catalogue (`allowed_registries` + approved references).
//!
//! Every entry must be deployable as-is. Reference-only upstreams (DNS servers,
//! one-shot CLIs, images that need root or egress) do not belong here.

pub struct TrustedImage {
    /// Human label of the workload.
    pub name: &'static str,
    /// What the tenant would use it for.
    pub purpose: &'static str,
    /// Fully qualified reference the platform deploys today.
    pub reference: &'static str,
    /// Upstream registry page of the image.
    pub registry_url: &'static str,
    /// Platform service kind it maps to.
    pub kind: &'static str,
    /// True for the four demo services of the hosting presentation.
    pub demo: bool,
}

/// Verified against the upstream registries on 2026-12-02.
pub const ENTRIES: &[TrustedImage] = &[
    // The four fixed templates. References are pinned and intentionally not
    // bumped with the generic-container list.
    TrustedImage {
        name: "Blog de desarrollador",
        purpose: "Sitio estático servido por nginx sin privilegios",
        reference: "docker.io/nginxinc/nginx-unprivileged:1.27-alpine",
        registry_url: "https://hub.docker.com/r/nginxinc/nginx-unprivileged",
        kind: "web",
        demo: true,
    },
    TrustedImage {
        name: "Base de datos de la tienda",
        purpose: "PostgreSQL para el comercio (modelo 3FN básico)",
        reference: "docker.io/library/postgres:17-alpine",
        registry_url: "https://hub.docker.com/_/postgres",
        kind: "database",
        demo: true,
    },
    TrustedImage {
        name: "Bóveda de archivos",
        purpose: "File Browser para imágenes y medios",
        reference: "docker.io/filebrowser/filebrowser:v2.63.23",
        registry_url: "https://hub.docker.com/r/filebrowser/filebrowser",
        kind: "storage",
        demo: true,
    },
    TrustedImage {
        name: "Forja git",
        purpose: "Forgejo para el repositorio de código misceláneo",
        reference: "codeberg.org/forgejo/forgejo:17-rootless",
        registry_url: "https://codeberg.org/forgejo/-/packages/container/forgejo",
        kind: "git",
        demo: true,
    },
    // Generic containers. All run as a non-root UID with one managed volume and
    // no egress.
    TrustedImage {
        name: "Uptime Kuma",
        purpose: "Monitorización de disponibilidad con panel web",
        reference: "docker.io/louislam/uptime-kuma:1",
        registry_url: "https://hub.docker.com/r/louislam/uptime-kuma",
        kind: "container",
        demo: false,
    },
    TrustedImage {
        name: "Node-RED",
        purpose: "Automatización visual de flujos",
        reference: "docker.io/nodered/node-red:5",
        registry_url: "https://hub.docker.com/r/nodered/node-red",
        kind: "container",
        demo: false,
    },
    TrustedImage {
        name: "n8n",
        purpose: "Automatización de flujos de trabajo",
        reference: "docker.io/n8nio/n8n:2",
        registry_url: "https://hub.docker.com/r/n8nio/n8n",
        kind: "container",
        demo: false,
    },
    TrustedImage {
        name: "Trilium Notes",
        purpose: "Notas jerárquicas con editor web",
        reference: "docker.io/triliumnext/trilium:v0.108.0",
        registry_url: "https://hub.docker.com/r/triliumnext/trilium",
        kind: "container",
        demo: false,
    },
    TrustedImage {
        name: "Memos",
        purpose: "Notas rápidas y diario personal",
        reference: "docker.io/neosmemo/memos:26.11.3",
        registry_url: "https://hub.docker.com/r/neosmemo/memos",
        kind: "container",
        demo: false,
    },
    TrustedImage {
        name: "Actual Budget",
        purpose: "Presupuesto personal con panel web",
        reference: "docker.io/actualbudget/actual-server:latest",
        registry_url: "https://hub.docker.com/r/actualbudget/actual-server",
        kind: "container",
        demo: false,
    },
    TrustedImage {
        name: "code-server",
        purpose: "VS Code en el navegador",
        reference: "docker.io/codercom/code-server:4.146.0",
        registry_url: "https://hub.docker.com/r/codercom/code-server",
        kind: "container",
        demo: false,
    },
    TrustedImage {
        name: "pgweb",
        purpose: "Consola SQL web para PostgreSQL",
        reference: "docker.io/sosedoff/pgweb:0.17.0",
        registry_url: "https://hub.docker.com/r/sosedoff/pgweb",
        kind: "container",
        demo: false,
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::images::ImageReference;

    #[test]
    fn every_entry_is_a_deployable_reference() {
        for entry in ENTRIES {
            assert!(
                matches!(
                    entry.kind,
                    "web" | "database" | "storage" | "git" | "container"
                ),
                "{} has a non-deployable kind {}",
                entry.name,
                entry.kind
            );
            assert!(
                ImageReference::parse(entry.reference).is_some(),
                "{} has an invalid reference {}",
                entry.name,
                entry.reference
            );
        }
    }
}
