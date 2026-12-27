# Keep Kotlinx Serialization generated serializers
-keepattributes *Annotation*, InnerClasses
-dontnote kotlinx.serialization.SerializationKt
-keep,includedescriptorclasses class app.aerocode.companion.**$$serializer { *; }
-keepclassmembers class app.aerocode.companion.** {
    *** Companion;
}

# OkHttp
-dontwarn okhttp3.**
-dontwarn okio.**

# AndroidX Security Crypto / Tink
-keep class com.google.crypto.tink.** { *; }
-dontwarn com.google.errorprone.annotations.**
