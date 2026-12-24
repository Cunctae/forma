// Compiles every Cunctum UI component for Android and checks how it behaves and looks.
// Build first: forma build --target android --out dist/android examples/cunctum
pluginManagement { repositories { google(); mavenCentral(); gradlePluginPortal() } }
dependencyResolutionManagement { repositories { google(); mavenCentral() } }
rootProject.name = "check"
