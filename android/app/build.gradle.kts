import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("org.jetbrains.kotlin.plugin.compose")
}

val nativeAbis = providers.environmentVariable("PG_ANDROID_ABIS").orElse("arm64-v8a,x86_64").get().split(",")
require(nativeAbis.isNotEmpty() && nativeAbis.all { it in setOf("arm64-v8a", "x86_64") }) { "Unsupported PG_ANDROID_ABIS" }
val flavours = listOf("proton", "axion")
val robolectricSdk by configurations.creating {
    isCanBeConsumed = false
    isTransitive = false
}

android {
    namespace = "io.narl.protongallery"
    compileSdk = 36
    buildToolsVersion = "37.0.0"
    ndkVersion = "30.0.16248370"
    defaultConfig {
        applicationId = "io.narl.protongallery"
        minSdk = 31
        targetSdk = 36
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
        versionCode = 1000
        versionName = "0.10.0"
        ndk { abiFilters += nativeAbis }
    }
    testBuildType = "device"
    buildFeatures { compose = true }
    // Two builds of one app. `proton` signs in to Proton only and has no Axion
    // code. `axion` is a separate app (its own ID, name and icon) that can
    // also sign in to a self-hosted Axion server: its Rust library is built
    // with `--features axion`, and `src/axion` holds its Kotlin side.
    flavorDimensions += "server"
    productFlavors {
        create("proton") { dimension = "server"; isDefault = true }
        create("axion") { dimension = "server"; applicationIdSuffix = ".axion" }
    }
    sourceSets.named("main") {
        assets.srcDir(layout.buildDirectory.dir("generated/basemap"))
    }
    for (flavour in flavours) sourceSets.named(flavour) {
        java.srcDir(layout.buildDirectory.dir("generated/$flavour/uniffi"))
        jniLibs.srcDir(layout.buildDirectory.dir("generated/$flavour/jniLibs"))
    }
    // Places reads the basemap straight from the APK, so it is stored as is.
    androidResources { noCompress += "pmtiles" }
    // Keys stay outside the checkout: scripts/build-signed-android.py and CI
    // pass them in the environment. Without them, these builds are unsigned.
    signingConfigs {
        create("fromEnvironment") {
            providers.environmentVariable("PG_ANDROID_KEYSTORE").orNull?.let { storeFile = file(it) }
            storePassword = providers.environmentVariable("PG_ANDROID_STORE_PASSWORD").orNull
            keyAlias = providers.environmentVariable("PG_ANDROID_KEY_ALIAS").orNull
            keyPassword = providers.environmentVariable("PG_ANDROID_KEY_PASSWORD").orNull
            storeType = "PKCS12"
        }
    }
    buildTypes {
        create("device") {
            initWith(getByName("debug"))
            applicationIdSuffix = ".testing"
            versionNameSuffix = "-testing"
            signingConfig = signingConfigs.getByName("fromEnvironment")
            matchingFallbacks += listOf("debug")
        }
        release {
            if (providers.environmentVariable("PG_ANDROID_KEYSTORE").isPresent) signingConfig = signingConfigs.getByName("fromEnvironment")
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
        }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    testOptions {
        unitTests.isIncludeAndroidResources = true
        unitTests.all {
            it.systemProperty("roborazzi.test.record", "true")
            // Print the whole stack trace of a failing test, so a failure
            // seen only on CI can be traced from the log.
            it.testLogging {
                events("failed")
                exceptionFormat = org.gradle.api.tasks.testing.logging.TestExceptionFormat.FULL
                showCauses = true
                showStackTraces = true
            }
            // The flavour's own host library, which scripts/build-android.sh copies there.
            val flavour = if (it.name.contains("Axion")) "axion" else "proton"
            it.systemProperty("jna.library.path", layout.buildDirectory.dir("generated/$flavour/host").get().asFile.absolutePath)
            // Resolve the SDK used by @Config(sdk = [34]) through Gradle's
            // repositories and CI cache. Robolectric otherwise downloads it
            // during the test run using a separate Maven client.
            it.inputs.files(robolectricSdk)
            it.jvmArgumentProviders.add(CommandLineArgumentProvider {
                listOf(
                    "-Drobolectric.offline=true",
                    "-Drobolectric.dependency.dir=${robolectricSdk.singleFile.parent}",
                )
            })
            providers.gradleProperty("pg.screenshot.photos").orNull?.let { directory ->
                val photos = rootProject.file(directory)
                it.systemProperty("pg.screenshot.photos", photos.absolutePath)
                it.inputs.dir(photos)
            }
        }
    }
    packaging { resources.excludes += "/META-INF/{AL2.0,LGPL2.1}" }
    lint {
        abortOnError = true
        informational += setOf("GradleDependency", "NewerVersionAvailable", "AndroidGradlePluginVersion", "OldTargetApi")
    }
}
kotlin { compilerOptions { jvmTarget.set(JvmTarget.JVM_17) } }
composeCompiler { stabilityConfigurationFiles.add(layout.projectDirectory.file("compose-stability.conf")) }

// The app's name per flavour and build type; the testing build says so.
androidComponents {
    onVariants { variant ->
        val name = (if (variant.flavorName == "axion") "Axion Gallery" else "Proton Gallery") +
            if (variant.buildType == "device") " Testing" else ""
        variant.resValues.put(variant.makeResValueKey("string", "app_name"), com.android.build.api.variant.ResValue(name))
    }
}

// The Rust library, its bindings and the host library for unit tests, per flavour.
val buildRust = flavours.associateWith { flavour ->
    tasks.register<Exec>("buildRust${flavour.replaceFirstChar(Char::uppercase)}") {
        group = "native"
        workingDir(rootProject.projectDir.parentFile)
        commandLine("bash", "scripts/build-android.sh", "native", flavour)
        // Native tools never need signing credentials, including in diagnostic output.
        environment = environment.filterKeys { it !in setOf("PG_ANDROID_STORE_PASSWORD", "PG_ANDROID_KEY_PASSWORD") }
        inputs.property("nativeAbis", nativeAbis)
        inputs.files(fileTree("../../crates/pg-mobile"))
        inputs.files("../../Cargo.toml", "../../Cargo.lock", "../../scripts/build-android.sh")
        outputs.dir(layout.buildDirectory.dir("generated/$flavour/uniffi"))
        outputs.dir(layout.buildDirectory.dir("generated/$flavour/jniLibs"))
        outputs.dir(layout.buildDirectory.dir("generated/$flavour/host"))
    }
}
// The offline Places basemap, checked against its pinned SHA-256. Without it
// Places draws the coarse outlines instead.
val fetchBasemap by tasks.registering(Exec::class) {
    group = "native"
    workingDir(rootProject.projectDir.parentFile)
    val target = layout.buildDirectory.file("generated/basemap/basemap-v1.pmtiles")
    commandLine("bash", "scripts/fetch-basemap.sh", target.get().asFile.absolutePath)
    inputs.file("../../scripts/fetch-basemap.sh")
    outputs.file(target)
}
tasks.named("preBuild") { dependsOn(fetchBasemap) }
// Each variant builds its own flavour's Rust library: preProtonDebugBuild, preAxionReleaseBuild, …
tasks.matching { task -> task.name.startsWith("pre") && task.name.endsWith("Build") }.configureEach {
    flavours.firstOrNull { name.startsWith("pre${it.replaceFirstChar(Char::uppercase)}") }?.let { dependsOn(buildRust.getValue(it)) }
}

dependencies {
    implementation("rustls:rustls-platform-verifier:0.1.1@aar")
    implementation("androidx.webkit:webkit:1.14.0")
    implementation("androidx.core:core-ktx:1.17.0")
    implementation("androidx.activity:activity-compose:1.11.0")
    implementation("androidx.lifecycle:lifecycle-runtime-compose:2.9.4")
    implementation("androidx.lifecycle:lifecycle-viewmodel-compose:2.9.4")
    implementation("androidx.compose.ui:ui:1.11.3")
    implementation("androidx.compose.foundation:foundation:1.11.3")
    implementation("androidx.compose.material3:material3:1.4.0")
    implementation("androidx.compose.material:material-icons-core:1.7.8")
    implementation("androidx.work:work-runtime-ktx:2.12.0")
    implementation("androidx.media3:media3-exoplayer:1.10.0")
    implementation("androidx.media3:media3-ui:1.10.0")
    implementation("net.java.dev.jna:jna:5.17.0@aar")
    androidTestImplementation("androidx.test:runner:1.7.0")
    androidTestImplementation("androidx.test.ext:junit:1.3.0")
    testImplementation("junit:junit:4.13.2")
    testImplementation("org.robolectric:robolectric:4.16")
    robolectricSdk("org.robolectric:android-all-instrumented:14-robolectric-10818077-i7")
    testImplementation("androidx.compose.ui:ui-test-junit4:1.11.3")
    testImplementation("io.github.takahirom.roborazzi:roborazzi-compose:1.76.0")
    testImplementation("io.github.takahirom.roborazzi:roborazzi:1.76.0")
    // Host-only JNA native resources exercise the generated Kotlin/Rust ABI.
    testRuntimeOnly("net.java.dev.jna:jna:5.17.0@jar")
    debugImplementation("androidx.compose.ui:ui-test-manifest:1.11.3")
}
