plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("org.jetbrains.kotlin.plugin.compose")
}

// Raiz do repositório (workspace Cargo com empeto-core e empeto-ffi).
val repoRoot = rootProject.projectDir.parentFile
val uniffiOut = layout.buildDirectory.dir("generated/uniffi")
val rustJniLibs = layout.buildDirectory.dir("rustJniLibs")
// Compila o núcleo para Android só quando pedido (-Pempeto.rust=true no CI). Sem isso o APK compila, mas não
// tem a biblioteca nativa: serve para checar o Kotlin num notebook sem NDK.
val buildRust = (findProperty("empeto.rust") as String?) == "true"

android {
    namespace = "com.academialuis.empeto"
    compileSdk = 35

    defaultConfig {
        // App beta paralelo: não toca no app principal (com.academialuis.workout) nem nos dados dele.
        applicationId = "com.academialuis.workout.beta"
        minSdk = 26
        targetSdk = 35
        versionCode = 3
        versionName = "1.0.0-alpha02"
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
    }

    signingConfigs {
        // Mesmos Secrets do app principal (variáveis do CI). Sem eles, usa a chave de depuração local.
        System.getenv("KEYSTORE")?.let { ks ->
            create("release") {
                storeFile = file(ks)
                storePassword = System.getenv("KEYSTORE_PASSWORD")
                keyAlias = System.getenv("KEY_ALIAS")
                keyPassword = System.getenv("KEY_PASSWORD") ?: System.getenv("KEYSTORE_PASSWORD")
            }
        }
    }

    buildTypes {
        release {
            // shortcut: sem R8 na M0 (regras para JNA/UniFFI entram com a M7, junto do teste do APK de release).
            isMinifyEnabled = false
            signingConfig = signingConfigs.findByName("release") ?: signingConfigs.getByName("debug")
        }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    kotlinOptions { jvmTarget = "17" }
    buildFeatures { compose = true }
    // Robolectric (testes de UI e capturas de tela) precisa dos recursos do app.
    testOptions { unitTests.isIncludeAndroidResources = true }
    androidResources { generateLocaleConfig = false }
    sourceSets["main"].kotlin.srcDir(uniffiOut)
    sourceSets["main"].jniLibs.srcDir(rustJniLibs)
}

// Classes Kotlin geradas pelo UniFFI a partir da biblioteca do host (a interface é a mesma em todas as ABIs).
val uniffiBindings by tasks.registering(Exec::class) {
    workingDir = repoRoot
    inputs.dir(File(repoRoot, "crates/empeto-ffi/src"))
    inputs.dir(File(repoRoot, "src"))
    outputs.dir(uniffiOut)
    commandLine(
        "sh", "-c",
        "cargo build -q -p empeto-ffi --lib && " +
            "cargo run -q -p empeto-ffi --features cli --bin uniffi-bindgen -- generate " +
            "--library target/debug/libempeto_ffi.so --language kotlin --no-format --out-dir '${uniffiOut.get().asFile}'",
    )
}

// Biblioteca nativa do núcleo para o APK (mesmo NDK da versão Slint).
val cargoNdk by tasks.registering(Exec::class) {
    workingDir = repoRoot
    onlyIf { buildRust }
    outputs.dir(rustJniLibs)
    commandLine(
        "cargo", "ndk", "-t", "arm64-v8a", "-t", "x86_64", "-P", "26",
        "-o", rustJniLibs.get().asFile.absolutePath, "build", "-p", "empeto-ffi", "--release",
    )
}

tasks.named("preBuild") { dependsOn(uniffiBindings, cargoNdk) }

// Testes JVM chamam o núcleo de verdade: a biblioteca do host (target/debug) gerada por uniffiBindings.
tasks.withType<Test>().configureEach {
    dependsOn(uniffiBindings)
    systemProperty("jna.library.path", File(repoRoot, "target/debug").absolutePath)
    systemProperty("empeto.fixtures", File(repoRoot, "tests/fixtures").absolutePath)
    // Capturas de tela (Roborazzi) sempre gravadas em build/outputs/roborazzi; o CI publica como artefato.
    systemProperty("roborazzi.test.record", "true")
    systemProperty("robolectric.pixelCopyRenderMode", "hardware")
}

dependencies {
    val composeBom = platform("androidx.compose:compose-bom:2024.12.01")
    implementation(composeBom)
    implementation("androidx.core:core-ktx:1.15.0")
    implementation("androidx.activity:activity-compose:1.9.3")
    implementation("androidx.lifecycle:lifecycle-runtime-compose:2.8.7")
    implementation("androidx.lifecycle:lifecycle-viewmodel-compose:2.8.7")
    implementation("androidx.compose.ui:ui")
    implementation("androidx.compose.material3:material3")
    implementation("androidx.navigation:navigation-compose:2.8.5")
    // Tela de abertura igual do Android 8 ao 15 (Apache-2.0).
    implementation("androidx.core:core-splashscreen:1.0.1")
    // Troca de idioma do app em tempo real e "Idioma do app" nas configurações do Android 13+ (Apache-2.0).
    implementation("androidx.appcompat:appcompat:1.7.0")
    // Runtime exigido pelo código gerado pelo UniFFI (JNA, Apache-2.0 / LGPL-2.1: usamos a Apache-2.0).
    implementation("net.java.dev.jna:jna:5.17.0@aar")

    testImplementation("junit:junit:4.13.2")
    // JNA para desktop (o AAR só traz as bibliotecas nativas do Android).
    testImplementation("net.java.dev.jna:jna:5.17.0")
    testImplementation("org.jetbrains.kotlinx:kotlinx-coroutines-test:1.9.0")
    testImplementation("org.robolectric:robolectric:4.14.1")
    testImplementation("androidx.test:core:1.6.1")
    testImplementation(composeBom)
    testImplementation("androidx.compose.ui:ui-test-junit4")
    debugImplementation("androidx.compose.ui:ui-test-manifest")
    // Capturas de tela de referência (Apache-2.0).
    testImplementation("io.github.takahirom.roborazzi:roborazzi:1.32.2")
    testImplementation("io.github.takahirom.roborazzi:roborazzi-compose:1.32.2")
}
