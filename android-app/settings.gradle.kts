// Interface Kotlin + Jetpack Compose do EMPETO (migração, docs/ANALISE_EVOLUCAO.md seção 4).
// Até a 1.0.0 gera só o app beta (com.academialuis.workout.beta), instalável ao lado do app principal.
pluginManagement {
    repositories {
        google()
        mavenCentral()
        gradlePluginPortal()
    }
}
dependencyResolutionManagement {
    repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS)
    repositories {
        google()
        mavenCentral()
    }
}
rootProject.name = "EMPETO"
include(":app")
