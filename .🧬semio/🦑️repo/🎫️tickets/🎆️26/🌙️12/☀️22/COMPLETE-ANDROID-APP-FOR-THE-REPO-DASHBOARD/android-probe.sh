#!/bin/sh
# usage: android-probe.sh <gradle project dir> <tasks...>
R=/Users/ueli/Documents/semio
export JAVA_HOME="$R/.cache/b/t/m/native/temurin/21.0.13.1-48067f2b7c958ed1" GRADLE_USER_HOME="$R/.cache/b/d/m/gradle" ANDROID_HOME="$HOME/Library/Android/sdk"
project="$1"; shift
exec "$JAVA_HOME/bin/java" -cp "$R/.cache/b/t/m/native/gradle/9.9.4-b2e9488498a2495d/lib/gradle-gradle-cli-main-9.9.4.jar" org.gradle.launcher.GradleMain --project-dir "$project" "$@"
