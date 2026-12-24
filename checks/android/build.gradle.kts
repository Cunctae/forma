plugins {
    id("com.android.library") version "9.5.3"
    id("org.jetbrains.kotlin.plugin.compose") version "2.5.0"
}

android {
    namespace = "check"
    compileSdk { version = release(37) { minorApiLevel = 1 } }
    defaultConfig { minSdk = 24 }
    sourceSets["main"].kotlin.directories.add("../../dist/android")
    testOptions.unitTests.isIncludeAndroidResources = true
}

kotlin { compilerOptions { allWarningsAsErrors = true } }

dependencies {
    implementation(platform("androidx.compose:compose-bom:2026.12.00"))
    implementation("androidx.compose.material3:material3")
    testImplementation("androidx.compose.ui:ui-test-junit4")
    debugImplementation("androidx.compose.ui:ui-test-manifest")
    testImplementation("org.robolectric:robolectric:4.18.1")
}

tasks.withType<Test> { testLogging { events("passed", "failed"); setExceptionFormat("full"); showStandardStreams = false } }
