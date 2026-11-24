// Generated from the Podman API definitions. Do not edit by hand.
// Regenerate with `cargo xtask`.

fn null_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::de::DeserializeOwned + Default,
{
    <Option<T> as serde::Deserialize>::deserialize(deserializer).map(Option::unwrap_or_default)
}

#[doc = "`AccessMode`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct AccessMode {
    #[serde(
        rename = "BlockVolume",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub block_volume: ::std::option::Option<TypeBlock>,
    #[serde(
        rename = "MountVolume",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub mount_volume: ::std::option::Option<TypeMount>,
    #[serde(
        rename = "Scope",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub scope: ::std::option::Option<Scope>,
    #[serde(
        rename = "Sharing",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub sharing: ::std::option::Option<SharingMode>,
}
#[doc = "`Address`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct Address {
    #[serde(
        rename = "Addr",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub addr: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "PrefixLength",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub prefix_length: ::std::option::Option<i64>,
}
#[doc = "`AttestationProperties`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct AttestationProperties {
    #[serde(rename = "For", skip_serializing_if = "::std::option::Option::is_none")]
    pub for_: ::std::option::Option<Digest>,
}
#[doc = "AuthConfig contains authorization information for connecting to a Registry"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct AuthConfig {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub auth: ::std::option::Option<::std::string::String>,
    #[doc = "Email is an optional value associated with the username.\nThis field is deprecated and will be removed in a later\nversion of docker."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub email: ::std::option::Option<::std::string::String>,
    #[doc = "IdentityToken is used to authenticate the user and get\nan access token for the registry."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub identitytoken: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub password: ::std::option::Option<::std::string::String>,
    #[doc = "RegistryToken is a bearer token to be sent to a registry"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub registrytoken: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub serveraddress: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub username: ::std::option::Option<::std::string::String>,
}
#[doc = "AuthReport describes the response for authentication check"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct AuthReport {
    #[serde(
        rename = "IdentityToken",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub identity_token: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Status",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub status: ::std::option::Option<::std::string::String>,
}
#[doc = "AuthenticateOKBody authenticate o k body"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct AuthenticateOkBody {
    #[doc = "An opaque token used to authenticate a user after a successful login"]
    #[serde(rename = "IdentityToken")]
    pub identity_token: ::std::string::String,
    #[doc = "The status of the authentication"]
    #[serde(rename = "Status")]
    pub status: ::std::string::String,
}
#[doc = "`AutoUserNsOptions`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct AutoUserNsOptions {
    #[doc = "AdditionalGIDMappings specified additional GID mappings to include in\nthe generated user namespace."]
    #[serde(
        rename = "AdditionalGIDMappings",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub additional_gid_mappings: ::std::vec::Vec<IdMap>,
    #[doc = "AdditionalUIDMappings specified additional UID mappings to include in\nthe generated user namespace."]
    #[serde(
        rename = "AdditionalUIDMappings",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub additional_uid_mappings: ::std::vec::Vec<IdMap>,
    #[doc = "GroupFile to use if the container uses a volume."]
    #[serde(
        rename = "GroupFile",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub group_file: ::std::option::Option<::std::string::String>,
    #[doc = "InitialSize defines the minimum size for the user namespace.\nThe created user namespace will have at least this size."]
    #[serde(
        rename = "InitialSize",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub initial_size: ::std::option::Option<i64>,
    #[doc = "PasswdFile to use if the container uses a volume."]
    #[serde(
        rename = "PasswdFile",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub passwd_file: ::std::option::Option<::std::string::String>,
    #[doc = "Size defines the size for the user namespace.  If it is set to a\nvalue bigger than 0, the user namespace will have exactly this size.\nIf it is not set, some heuristics will be used to find its size."]
    #[serde(
        rename = "Size",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub size: ::std::option::Option<i64>,
}
#[doc = "`Availability`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
#[serde(transparent)]
pub struct Availability(pub ::std::string::String);
impl ::std::ops::Deref for Availability {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Availability> for ::std::string::String {
    fn from(value: Availability) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Availability {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::std::fmt::Display for Availability {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
impl ::std::str::FromStr for Availability {
    type Err = ::std::convert::Infallible;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.to_string()))
    }
}
#[doc = "`BindOptions`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct BindOptions {
    #[serde(
        rename = "CreateMountpoint",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub create_mountpoint: ::std::option::Option<bool>,
    #[serde(
        rename = "NonRecursive",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub non_recursive: ::std::option::Option<bool>,
    #[serde(
        rename = "Propagation",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub propagation: ::std::option::Option<Propagation>,
    #[doc = "ReadOnlyForceRecursive raises an error if the mount cannot be made recursively read-only."]
    #[serde(
        rename = "ReadOnlyForceRecursive",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub read_only_force_recursive: ::std::option::Option<bool>,
    #[doc = "ReadOnlyNonRecursive makes the mount non-recursively read-only, but still leaves the mount recursive\n(unless NonRecursive is set to true in conjunction)."]
    #[serde(
        rename = "ReadOnlyNonRecursive",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub read_only_non_recursive: ::std::option::Option<bool>,
}
#[doc = "`CacheLibImage`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct CacheLibImage(pub ::serde_json::Map<::std::string::String, ::serde_json::Value>);
impl ::std::ops::Deref for CacheLibImage {
    type Target = ::serde_json::Map<::std::string::String, ::serde_json::Value>;
    fn deref(&self) -> &::serde_json::Map<::std::string::String, ::serde_json::Value> {
        &self.0
    }
}
impl ::std::convert::From<CacheLibImage>
    for ::serde_json::Map<::std::string::String, ::serde_json::Value>
{
    fn from(value: CacheLibImage) -> Self {
        value.0
    }
}
impl ::std::convert::From<::serde_json::Map<::std::string::String, ::serde_json::Value>>
    for CacheLibImage
{
    fn from(value: ::serde_json::Map<::std::string::String, ::serde_json::Value>) -> Self {
        Self(value)
    }
}
#[doc = "CapacityRange describes the minimum and maximum capacity a volume should be\ncreated with"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct CapacityRange {
    #[doc = "LimitBytes specifies that a volume must not be bigger than this. The\nvalue of 0 indicates an unspecified maximum"]
    #[serde(
        rename = "LimitBytes",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub limit_bytes: ::std::option::Option<i64>,
    #[doc = "RequiredBytes specifies that a volume must be at least this big. The\nvalue of 0 indicates an unspecified minimum."]
    #[serde(
        rename = "RequiredBytes",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub required_bytes: ::std::option::Option<i64>,
}
#[doc = "`CgroupSpec`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
#[serde(transparent)]
pub struct CgroupSpec(pub ::std::string::String);
impl ::std::ops::Deref for CgroupSpec {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<CgroupSpec> for ::std::string::String {
    fn from(value: CgroupSpec) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for CgroupSpec {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::std::fmt::Display for CgroupSpec {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
impl ::std::str::FromStr for CgroupSpec {
    type Err = ::std::convert::Infallible;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.to_string()))
    }
}
#[doc = "CgroupnsMode represents the cgroup namespace mode of the container"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
#[serde(transparent)]
pub struct CgroupnsMode(pub ::std::string::String);
impl ::std::ops::Deref for CgroupnsMode {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<CgroupnsMode> for ::std::string::String {
    fn from(value: CgroupnsMode) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for CgroupnsMode {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::std::fmt::Display for CgroupnsMode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
impl ::std::str::FromStr for CgroupnsMode {
    type Err = ::std::convert::Infallible;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.to_string()))
    }
}
#[doc = "Can be one of:\n\n`0`: Modified (\"C\")\n`1`: Added (\"A\")\n`2`: Deleted (\"D\")"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct ChangeType(pub i64);
impl ::std::ops::Deref for ChangeType {
    type Target = i64;
    fn deref(&self) -> &i64 {
        &self.0
    }
}
impl ::std::convert::From<ChangeType> for i64 {
    fn from(value: ChangeType) -> Self {
        value.0
    }
}
impl ::std::convert::From<i64> for ChangeType {
    fn from(value: i64) -> Self {
        Self(value)
    }
}
impl ::std::fmt::Display for ChangeType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
impl ::std::str::FromStr for ChangeType {
    type Err = <i64 as ::std::str::FromStr>::Err;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.parse()?))
    }
}
#[doc = "`ClusterOptions`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct ClusterOptions(pub ::serde_json::Map<::std::string::String, ::serde_json::Value>);
impl ::std::ops::Deref for ClusterOptions {
    type Target = ::serde_json::Map<::std::string::String, ::serde_json::Value>;
    fn deref(&self) -> &::serde_json::Map<::std::string::String, ::serde_json::Value> {
        &self.0
    }
}
impl ::std::convert::From<ClusterOptions>
    for ::serde_json::Map<::std::string::String, ::serde_json::Value>
{
    fn from(value: ClusterOptions) -> Self {
        value.0
    }
}
impl ::std::convert::From<::serde_json::Map<::std::string::String, ::serde_json::Value>>
    for ClusterOptions
{
    fn from(value: ::serde_json::Map<::std::string::String, ::serde_json::Value>) -> Self {
        Self(value)
    }
}
#[doc = "ClusterVolume contains options and information specific to, and only present\non, Swarm CSI cluster volumes."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ClusterVolume {
    #[serde(
        rename = "CreatedAt",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub created_at: ::std::option::Option<::std::string::String>,
    #[doc = "ID is the Swarm ID of the volume. Because cluster volumes are Swarm\nobjects, they have an ID, unlike non-cluster volumes, which only have a\nName. This ID can be used to refer to the cluster volume."]
    #[serde(rename = "ID", skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Info",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub info: ::std::option::Option<Info>,
    #[doc = "PublishStatus contains the status of the volume as it pertains to its\npublishing on Nodes."]
    #[serde(
        rename = "PublishStatus",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub publish_status: ::std::vec::Vec<PublishStatus>,
    #[serde(
        rename = "Spec",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub spec: ::std::option::Option<ClusterVolumeSpec>,
    #[serde(
        rename = "UpdatedAt",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub updated_at: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Version",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub version: ::std::option::Option<Version>,
}
#[doc = "`ClusterVolumeSpec`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ClusterVolumeSpec {
    #[serde(
        rename = "AccessMode",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub access_mode: ::std::option::Option<AccessMode>,
    #[serde(
        rename = "AccessibilityRequirements",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub accessibility_requirements: ::std::option::Option<TopologyRequirement>,
    #[serde(
        rename = "Availability",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub availability: ::std::option::Option<Availability>,
    #[serde(
        rename = "CapacityRange",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub capacity_range: ::std::option::Option<CapacityRange>,
    #[doc = "Group defines the volume group of this volume. Volumes belonging to the\nsame group can be referred to by group name when creating Services.\nReferring to a volume by group instructs swarm to treat volumes in that\ngroup interchangeably for the purpose of scheduling. Volumes with an\nempty string for a group technically all belong to the same, emptystring\ngroup."]
    #[serde(
        rename = "Group",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub group: ::std::option::Option<::std::string::String>,
    #[doc = "Secrets defines Swarm Secrets that are passed to the CSI storage plugin\nwhen operating on this volume."]
    #[serde(
        rename = "Secrets",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub secrets: ::std::vec::Vec<Secret>,
}
#[doc = "`ComponentVersion`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ComponentVersion {
    #[serde(
        rename = "Details",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub details: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(
        rename = "Name",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Version",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub version: ::std::option::Option<::std::string::String>,
}
#[doc = "It should hold only portable information about the container.\nHere, \"portable\" means \"independent from the host we are running on\".\nNon-portable information *should* appear in HostConfig.\nAll fields added to this struct must be marked `omitempty` to keep getting\npredictable hashes from the old `v1Compatibility` configuration."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct Config {
    #[serde(
        rename = "ArgsEscaped",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub args_escaped: ::std::option::Option<bool>,
    #[serde(
        rename = "AttachStderr",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub attach_stderr: ::std::option::Option<bool>,
    #[serde(
        rename = "AttachStdin",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub attach_stdin: ::std::option::Option<bool>,
    #[serde(
        rename = "AttachStdout",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub attach_stdout: ::std::option::Option<bool>,
    #[serde(rename = "Cmd", skip_serializing_if = "::std::option::Option::is_none")]
    pub cmd: ::std::option::Option<StrSlice>,
    #[serde(
        rename = "Domainname",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub domainname: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Entrypoint",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub entrypoint: ::std::option::Option<StrSlice>,
    #[serde(
        rename = "Env",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub env: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "ExposedPorts",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub exposed_ports: ::std::option::Option<PortSet>,
    #[serde(
        rename = "Healthcheck",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub healthcheck: ::std::option::Option<HealthcheckConfig>,
    #[serde(
        rename = "Hostname",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub hostname: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Image",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub image: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Labels",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub labels: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "Mac Address of the container.\n\nDeprecated: this field is deprecated since API v1.44. Use EndpointSettings.MacAddress instead."]
    #[serde(
        rename = "MacAddress",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub mac_address: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "NetworkDisabled",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub network_disabled: ::std::option::Option<bool>,
    #[serde(
        rename = "OnBuild",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub on_build: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "OpenStdin",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub open_stdin: ::std::option::Option<bool>,
    #[serde(
        rename = "Shell",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub shell: ::std::option::Option<StrSlice>,
    #[serde(
        rename = "StdinOnce",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub stdin_once: ::std::option::Option<bool>,
    #[serde(
        rename = "StopSignal",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub stop_signal: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "StopTimeout",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub stop_timeout: ::std::option::Option<i64>,
    #[serde(rename = "Tty", skip_serializing_if = "::std::option::Option::is_none")]
    pub tty: ::std::option::Option<bool>,
    #[serde(
        rename = "User",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub user: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Volumes",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub volumes: ::std::collections::HashMap<
        ::std::string::String,
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    #[serde(
        rename = "WorkingDir",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub working_dir: ::std::option::Option<::std::string::String>,
}
#[doc = "ConfigReference specifies the source which provides a network's configuration"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ConfigReference {
    #[serde(
        rename = "Network",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub network: ::std::option::Option<::std::string::String>,
}
#[doc = "ConmonInfo describes the conmon executable being used"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ConmonInfo {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub package: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub path: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub version: ::std::option::Option<::std::string::String>,
}
#[doc = "ConnectOptions represents the data to be used to connect a container to the\nnetwork."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ConnectOptions {
    #[serde(
        rename = "Container",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub container: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "EndpointConfig",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub endpoint_config: ::std::option::Option<EndpointSettings>,
}
#[doc = "`Consistency`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
#[serde(transparent)]
pub struct Consistency(pub ::std::string::String);
impl ::std::ops::Deref for Consistency {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Consistency> for ::std::string::String {
    fn from(value: Consistency) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Consistency {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::std::fmt::Display for Consistency {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
impl ::std::str::FromStr for Consistency {
    type Err = ::std::convert::Infallible;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.to_string()))
    }
}
#[doc = "`Container`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct Container {
    #[serde(
        rename = "Command",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub command: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Config",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub config: ::std::option::Option<Config>,
    #[serde(
        rename = "Created",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub created: ::std::option::Option<i64>,
    #[serde(
        rename = "DefaultReadOnlyNonRecursive",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub default_read_only_non_recursive: ::std::option::Option<bool>,
    #[serde(
        rename = "HostConfig",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub host_config: ::std::option::Option<HostConfig>,
    #[serde(rename = "Id", skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Image",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub image: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "ImageID",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub image_id: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Labels",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub labels: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(
        rename = "Mounts",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub mounts: ::std::vec::Vec<MountPoint>,
    #[serde(
        rename = "Name",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Names",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub names: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "NetworkSettings",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub network_settings: ::std::option::Option<SummaryNetworkSettings>,
    #[serde(
        rename = "NetworkingConfig",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub networking_config: ::std::option::Option<NetworkingConfig>,
    #[serde(
        rename = "Platform",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub platform: ::std::option::Option<Platform>,
    #[serde(
        rename = "Ports",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub ports: ::std::vec::Vec<Port>,
    #[serde(
        rename = "SizeRootFs",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub size_root_fs: ::std::option::Option<i64>,
    #[serde(
        rename = "SizeRw",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub size_rw: ::std::option::Option<i64>,
    #[serde(
        rename = "State",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub state: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Status",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub status: ::std::option::Option<::std::string::String>,
}
#[doc = "`ContainerBasicConfig`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ContainerBasicConfig {
    #[doc = "Annotations are key-value options passed into the container runtime\nthat can be used to trigger special behavior.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub annotations: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "Command is the container's command.\nIf not given and Image is specified, this will be populated by the\nimage's configuration.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub command: ::std::vec::Vec<::std::string::String>,
    #[doc = "ConmonPidFile is a path at which a PID file for Conmon will be\nplaced.\nIf not given, a default location will be used.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub conmon_pid_file: ::std::option::Option<::std::string::String>,
    #[doc = "ContainerCreateCommand is the command that was used to create this\ncontainer.\nThis will be shown in the output of Inspect() on the container, and\nmay also be used by some tools that wish to recreate the container\n(e.g. `podman generate systemd --new`).\nOptional."]
    #[serde(
        rename = "containerCreateCommand",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub container_create_command: ::std::vec::Vec<::std::string::String>,
    #[doc = "DependencyContainers is an array of containers this container\ndepends on. Dependency containers must be started before this\ncontainer. Dependencies can be specified by name or full/partial ID.\nOptional."]
    #[serde(
        rename = "dependencyContainers",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub dependency_containers: ::std::vec::Vec<::std::string::String>,
    #[doc = "Entrypoint is the container's entrypoint.\nIf not given and Image is specified, this will be populated by the\nimage's configuration.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub entrypoint: ::std::vec::Vec<::std::string::String>,
    #[doc = "Env is a set of environment variables that will be set in the\ncontainer.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub env: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "EnvHost indicates that the host environment should be added to container\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub env_host: ::std::option::Option<bool>,
    #[doc = "EnvMerge takes the specified environment variables from image and preprocess them before injecting them into the\ncontainer.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub envmerge: ::std::vec::Vec<::std::string::String>,
    #[doc = "GroupEntry specifies an arbitrary string to append to the container's /etc/group file.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub group_entry: ::std::option::Option<::std::string::String>,
    #[doc = "Hostname is the container's hostname. If not set, the hostname will\nnot be modified (if UtsNS is not private) or will be set to the\ncontainer ID (if UtsNS is private).\nConflicts with UtsNS if UtsNS is not set to private.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub hostname: ::std::option::Option<::std::string::String>,
    #[doc = "HostUsers is a list of host usernames or UIDs to add to the container\netc/passwd file"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub hostusers: ::std::vec::Vec<::std::string::String>,
    #[doc = "EnvHTTPProxy indicates that the http host proxy environment variables\nshould be added to container\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub httpproxy: ::std::option::Option<bool>,
    #[doc = "InitContainerType describes if this container is an init container\nand if so, what type: always or once.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub init_container_type: ::std::option::Option<::std::string::String>,
    #[doc = "Labels are key-value pairs that are used to add metadata to\ncontainers.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub labels: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub log_configuration: ::std::option::Option<LogConfigLibpod>,
    #[doc = "Passwd is a container run option that determines if we are validating users/groups before running the container"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub manage_password: ::std::option::Option<bool>,
    #[doc = "Name is the name the container will be given.\nIf no name is provided, one will be randomly generated.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    #[doc = "OCIRuntime is the name of the OCI runtime that will be used to create\nthe container.\nIf not specified, the default will be used.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub oci_runtime: ::std::option::Option<::std::string::String>,
    #[doc = "PasswdEntry specifies an arbitrary string to append to the container's /etc/passwd file.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub passwd_entry: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub personality: ::std::option::Option<LinuxPersonality>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub pidns: ::std::option::Option<Namespace>,
    #[doc = "Pod is the ID of the pod the container will join.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub pod: ::std::option::Option<::std::string::String>,
    #[doc = "Remove indicates if the container should be removed once it has been started\nand exits.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub remove: ::std::option::Option<bool>,
    #[doc = "RemoveImage indicates that the container should remove the image it\nwas created from after it exits.\nOnly allowed if Remove is set to true and Image, not Rootfs, is in\nuse.\nOptional."]
    #[serde(
        rename = "removeImage",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub remove_image: ::std::option::Option<bool>,
    #[doc = "RestartPolicy is the container's restart policy - an action which\nwill be taken when the container exits.\nIf not given, the default policy, which does nothing, will be used.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub restart_policy: ::std::option::Option<::std::string::String>,
    #[doc = "RestartRetries is the number of attempts that will be made to restart\nthe container.\nOnly available when RestartPolicy is set to \"on-failure\".\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub restart_tries: ::std::option::Option<i64>,
    #[doc = "Determine how to handle the NOTIFY_SOCKET - do we participate or pass it through\n\"container\" - let the OCI runtime deal with it, advertise conmon's MAINPID\n\"conmon-only\" - advertise conmon's MAINPID, send READY when started, don't pass to OCI\n\"ignore\" - unset NOTIFY_SOCKET\nOptional."]
    #[serde(
        rename = "sdnotifyMode",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub sdnotify_mode: ::std::option::Option<::std::string::String>,
    #[doc = "EnvSecrets are secrets that will be set as environment variables\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub secret_env: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "Stdin is whether the container will keep its STDIN open.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub stdin: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub stop_signal: ::std::option::Option<Signal>,
    #[doc = "StopTimeout is a timeout between the container's stop signal being\nsent and SIGKILL being sent.\nIf not provided, the default will be used.\nIf 0 is used, stop signal will not be sent, and SIGKILL will be sent\ninstead.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub stop_timeout: ::std::option::Option<i64>,
    #[doc = "Sysctl sets kernel parameters for the container"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub sysctl: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "Systemd is whether the container will be started in systemd mode.\nValid options are \"true\", \"false\", and \"always\".\n\"true\" enables this mode only if the binary run in the container is\nsbin/init or systemd. \"always\" unconditionally enables systemd mode.\n\"false\" unconditionally disables systemd mode.\nIf enabled, mounts and stop signal will be modified.\nIf set to \"always\" or set to \"true\" and conditionally triggered,\nconflicts with StopSignal.\nIf not specified, \"false\" will be assumed.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub systemd: ::std::option::Option<::std::string::String>,
    #[doc = "Terminal is whether the container will create a PTY.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub terminal: ::std::option::Option<bool>,
    #[doc = "Timeout is a maximum time in seconds the container will run before\nmain process is sent SIGKILL.\nIf 0 is used, signal will not be sent. Container can run indefinitely\nif they do not stop after the default termination signal.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub timeout: ::std::option::Option<i64>,
    #[doc = "Timezone is the timezone inside the container.\nLocal means it has the same timezone as the host machine\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub timezone: ::std::option::Option<::std::string::String>,
    #[doc = "UnsetEnv unsets the specified default environment variables from the image or from built-in or containers.conf\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub unsetenv: ::std::vec::Vec<::std::string::String>,
    #[doc = "UnsetEnvAll unsetall default environment variables from the image or from built-in or containers.conf\nUnsetEnvAll unsets all default environment variables from the image or from built-in\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub unsetenvall: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub utsns: ::std::option::Option<Namespace>,
}
#[doc = "ContainerCgroupConfig contains configuration information about a container's\ncgroups."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ContainerCgroupConfig {
    #[doc = "CgroupParent is the container's Cgroup parent.\nIf not set, the default for the current cgroup driver will be used.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cgroup_parent: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cgroupns: ::std::option::Option<Namespace>,
    #[doc = "CgroupsMode sets a policy for how cgroups will be created for the\ncontainer, including the ability to disable creation entirely.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cgroups_mode: ::std::option::Option<::std::string::String>,
}
#[doc = "ContainerCreateResponse is the response struct for creating a container"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct ContainerCreateResponse {
    #[doc = "ID of the container created"]
    #[serde(rename = "Id")]
    pub id: ::std::string::String,
    #[doc = "Warnings during container creation"]
    #[serde(deserialize_with = "null_default", rename = "Warnings")]
    pub warnings: ::std::vec::Vec<::std::string::String>,
}
#[doc = "ContainerHealthCheckConfig describes a container healthcheck with attributes\nlike command, retries, interval, start period, and timeout."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ContainerHealthCheckConfig {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub health_check_on_failure_action: ::std::option::Option<HealthCheckOnFailureAction>,
    #[doc = "HealthLogDestination defines the destination where the log is stored.\nTODO (6.0): In next major release convert it to pointer and use omitempty"]
    #[serde(
        rename = "healthLogDestination",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub health_log_destination: ::std::option::Option<::std::string::String>,
    #[doc = "HealthMaxLogCount is maximum number of attempts in the HealthCheck log file.\n('0' value means an infinite number of attempts in the log file).\nTODO (6.0): In next major release convert it to pointer and use omitempty"]
    #[serde(
        rename = "healthMaxLogCount",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub health_max_log_count: ::std::option::Option<i64>,
    #[doc = "HealthMaxLogSize is the maximum length in characters of stored HealthCheck log\n(\"0\" value means an infinite log length).\nTODO (6.0): In next major release convert it to pointer and use omitempty"]
    #[serde(
        rename = "healthMaxLogSize",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub health_max_log_size: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub healthconfig: ::std::option::Option<Schema2HealthConfig>,
    #[serde(
        rename = "startupHealthConfig",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub startup_health_config: ::std::option::Option<StartupHealthCheck>,
}
#[doc = "ContainerJSON is newly used struct along with MountPoint"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ContainerJson {
    #[serde(
        rename = "AppArmorProfile",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub app_armor_profile: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Args",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub args: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "Config",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub config: ::std::option::Option<Config>,
    #[serde(
        rename = "Created",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub created: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Driver",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub driver: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "ExecIDs",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub exec_i_ds: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "GraphDriver",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub graph_driver: ::std::option::Option<GraphDriverData>,
    #[serde(
        rename = "HostConfig",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub host_config: ::std::option::Option<HostConfig>,
    #[serde(
        rename = "HostnamePath",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub hostname_path: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "HostsPath",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub hosts_path: ::std::option::Option<::std::string::String>,
    #[serde(rename = "Id", skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Image",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub image: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "LogPath",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub log_path: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "MountLabel",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub mount_label: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Mounts",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub mounts: ::std::vec::Vec<MountPoint>,
    #[serde(
        rename = "Name",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "NetworkSettings",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub network_settings: ::std::option::Option<NetworkSettings>,
    #[serde(
        rename = "Node",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub node: ::std::option::Option<ContainerNode>,
    #[serde(
        rename = "Path",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub path: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Platform",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub platform: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "ProcessLabel",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub process_label: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "ResolvConfPath",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub resolv_conf_path: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "RestartCount",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub restart_count: ::std::option::Option<i64>,
    #[serde(
        rename = "SizeRootFs",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub size_root_fs: ::std::option::Option<i64>,
    #[serde(
        rename = "SizeRw",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub size_rw: ::std::option::Option<i64>,
    #[serde(
        rename = "State",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub state: ::std::option::Option<ContainerState>,
}
#[doc = "ContainerNetworkConfig contains information on a container's network\nconfiguration."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ContainerNetworkConfig {
    #[doc = "BaseHostsFile is the base file to create the `/etc/hosts` file inside the container.\nThis must either be an absolute path to a file on the host system, or one of the\nspecial flags `image` or `none`.\nIf it is empty it defaults to the base_hosts_file configuration in containers.conf.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub base_hosts_file: ::std::option::Option<::std::string::String>,
    #[doc = "CNINetworks is a list of CNI networks to join the container to.\nIf this list is empty, the default CNI network will be joined\ninstead. If at least one entry is present, we will not join the\ndefault network (unless it is part of this list).\nOnly available if NetNS is set to bridge.\nOptional.\nDeprecated: as of podman 4.0 use \"Networks\" instead."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub cni_networks: ::std::vec::Vec<::std::string::String>,
    #[doc = "DNSOptions is a set of DNS options that will be used in the\ncontainer's resolv.conf, replacing the host's DNS options which are\nused by default.\nConflicts with UseImageResolvConf.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub dns_option: ::std::vec::Vec<::std::string::String>,
    #[doc = "DNSSearch is a set of DNS search domains that will be used in the\ncontainer's resolv.conf, replacing the host's DNS search domains\nwhich are used by default.\nConflicts with UseImageResolvConf.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub dns_search: ::std::vec::Vec<::std::string::String>,
    #[doc = "DNSServers is a set of DNS servers that will be used in the\ncontainer's resolv.conf, replacing the host's DNS Servers which are\nused by default.\nConflicts with UseImageResolvConf.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub dns_server: ::std::vec::Vec<::std::string::String>,
    #[doc = "Expose is a number of ports that will be forwarded to the container\nif PublishExposedPorts is set.\nExpose is a map of uint16 (port number) to a string representing\nprotocol i.e map[uint16]string. Allowed protocols are \"tcp\", \"udp\", and \"sctp\", or some\ncombination of the three separated by commas.\nIf protocol is set to \"\" we will assume TCP.\nOnly available if NetNS is set to Bridge or Slirp, and\nPublishExposedPorts is set.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub expose: ::std::option::Option<::serde_json::Value>,
    #[doc = "HostAdd is a set of hosts which will be added to the container's\netc/hosts file.\nConflicts with UseImageHosts.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub hostadd: ::std::vec::Vec<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub netns: ::std::option::Option<Namespace>,
    #[doc = "NetworkOptions are additional options for each network\nOptional."]
    #[serde(default, skip_serializing_if = "::std::collections::HashMap::is_empty")]
    pub network_options:
        ::std::collections::HashMap<::std::string::String, ::std::vec::Vec<::std::string::String>>,
    #[doc = "Map of networks names or ids that the container should join.\nYou can request additional settings for each network, you can\nset network aliases, static ips, static mac address  and the\nnetwork interface name for this container on the specific network.\nIf the map is empty and the bridge network mode is set the container\nwill be joined to the default network.\nOptional."]
    #[serde(
        rename = "Networks",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub networks: ::std::collections::HashMap<::std::string::String, PerNetworkOptions>,
    #[doc = "PortBindings is a set of ports to map into the container.\nOnly available if NetNS is set to bridge, slirp, or pasta.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub portmappings: ::std::vec::Vec<PortMapping>,
    #[doc = "PublishExposedPorts will publish ports specified in the image to\nrandom unused ports (guaranteed to be above 1024) on the host.\nThis is based on ports set in Expose below, and any ports specified\nby the Image (if one is given).\nOnly available if NetNS is set to Bridge or Slirp.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub publish_image_ports: ::std::option::Option<bool>,
    #[doc = "UseImageHostname indicates that /etc/hostname should not be managed by\nPodman, and instead sourced from the image.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub use_image_hostname: ::std::option::Option<bool>,
    #[doc = "UseImageHosts indicates that /etc/hosts should not be managed by\nPodman, and instead sourced from the image.\nConflicts with HostAdd.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub use_image_hosts: ::std::option::Option<bool>,
    #[doc = "UseImageResolvConf indicates that resolv.conf should not be managed\nby Podman, but instead sourced from the image.\nConflicts with DNSServer, DNSSearch, DNSOption.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub use_image_resolve_conf: ::std::option::Option<bool>,
}
#[doc = "Statistics for an individual container network interface"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ContainerNetworkStats {
    #[serde(
        rename = "RxBytes",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub rx_bytes: ::std::option::Option<i64>,
    #[serde(
        rename = "RxDropped",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub rx_dropped: ::std::option::Option<i64>,
    #[serde(
        rename = "RxErrors",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub rx_errors: ::std::option::Option<i64>,
    #[serde(
        rename = "RxPackets",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub rx_packets: ::std::option::Option<i64>,
    #[serde(
        rename = "TxBytes",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub tx_bytes: ::std::option::Option<i64>,
    #[serde(
        rename = "TxDropped",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub tx_dropped: ::std::option::Option<i64>,
    #[serde(
        rename = "TxErrors",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub tx_errors: ::std::option::Option<i64>,
    #[serde(
        rename = "TxPackets",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub tx_packets: ::std::option::Option<i64>,
}
#[doc = "Deprecated: ContainerNode was used for the classic Docker Swarm standalone API. It will be removed in the next release."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ContainerNode {
    #[serde(
        rename = "Addr",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub addr: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Cpus",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpus: ::std::option::Option<i64>,
    #[serde(rename = "ID", skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[serde(rename = "IP", skip_serializing_if = "::std::option::Option::is_none")]
    pub ip: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Labels",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub labels: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(
        rename = "Memory",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub memory: ::std::option::Option<i64>,
    #[serde(
        rename = "Name",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
}
#[doc = "`ContainerResourceConfig`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ContainerResourceConfig {
    #[serde(
        rename = "intelRdt",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub intel_rdt: ::std::option::Option<LinuxIntelRdt>,
    #[doc = "OOMScoreAdj adjusts the score used by the OOM killer to determine\nprocesses to kill for the container's process.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub oom_score_adj: ::std::option::Option<i64>,
    #[doc = "Rlimits are POSIX rlimits to apply to the container.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub r_limits: ::std::vec::Vec<PosixRlimit>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub resource_limits: ::std::option::Option<LinuxResources>,
    #[doc = "IO read rate limit per cgroup per device, bytes per second"]
    #[serde(
        rename = "throttleReadBpsDevice",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub throttle_read_bps_device:
        ::std::collections::HashMap<::std::string::String, LinuxThrottleDevice>,
    #[doc = "IO read rate limit per cgroup per device, IO per second"]
    #[serde(
        rename = "throttleReadIOPSDevice",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub throttle_read_iops_device:
        ::std::collections::HashMap<::std::string::String, LinuxThrottleDevice>,
    #[doc = "IO write rate limit per cgroup per device, bytes per second"]
    #[serde(
        rename = "throttleWriteBpsDevice",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub throttle_write_bps_device:
        ::std::collections::HashMap<::std::string::String, LinuxThrottleDevice>,
    #[doc = "IO write rate limit per cgroup per device, IO per second"]
    #[serde(
        rename = "throttleWriteIOPSDevice",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub throttle_write_iops_device:
        ::std::collections::HashMap<::std::string::String, LinuxThrottleDevice>,
    #[doc = "CgroupConf are key-value options passed into the container runtime\nthat are used to configure cgroup v2.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub unified: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "Weight per cgroup per device, can override BlkioWeight"]
    #[serde(
        rename = "weightDevice",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub weight_device: ::std::collections::HashMap<::std::string::String, LinuxWeightDevice>,
}
#[doc = "ContainerSecurityConfig is a container's security features, including\nSELinux, Apparmor, and Seccomp."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ContainerSecurityConfig {
    #[doc = "ApparmorProfile is the name of the Apparmor profile the container\nwill use.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub apparmor_profile: ::std::option::Option<::std::string::String>,
    #[doc = "CapAdd are capabilities which will be added to the container.\nConflicts with Privileged.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub cap_add: ::std::vec::Vec<::std::string::String>,
    #[doc = "CapDrop are capabilities which will be removed from the container.\nConflicts with Privileged.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub cap_drop: ::std::vec::Vec<::std::string::String>,
    #[doc = "Groups are a list of supplemental groups the container's user will\nbe granted access to.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub groups: ::std::vec::Vec<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub idmappings: ::std::option::Option<IdMappingOptions>,
    #[doc = "LabelNested indicates whether or not the container is allowed to\nrun fully nested containers including SELinux labelling.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub label_nested: ::std::option::Option<bool>,
    #[doc = "Mask is the path we want to mask in the container. This masks the paths\ngiven in addition to the default list.\nOptional"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub mask: ::std::vec::Vec<::std::string::String>,
    #[doc = "NoNewPrivileges is whether the container will set the no new\nprivileges flag on create, which disables gaining additional\nprivileges (e.g. via setuid) in the container.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub no_new_privileges: ::std::option::Option<bool>,
    #[doc = "Privileged is whether the container is privileged.\nPrivileged does the following:\nAdds all devices on the system to the container.\nAdds all capabilities to the container.\nDisables Seccomp, SELinux, and Apparmor confinement.\n(Though SELinux can be manually re-enabled).\nTODO: this conflicts with things.\nTODO: this does more.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub privileged: ::std::option::Option<bool>,
    #[doc = "ProcOpts are the options used for the proc mount."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub procfs_opts: ::std::vec::Vec<::std::string::String>,
    #[doc = "ReadOnlyFilesystem indicates that everything will be mounted\nas read-only.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub read_only_filesystem: ::std::option::Option<bool>,
    #[doc = "ReadWriteTmpfs indicates that when running with a ReadOnlyFilesystem\nmount temporary file systems.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub read_write_tmpfs: ::std::option::Option<bool>,
    #[doc = "SeccompPolicy determines which seccomp profile gets applied\nthe container. valid values: empty,default,image"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub seccomp_policy: ::std::option::Option<::std::string::String>,
    #[doc = "SeccompProfilePath is the path to a JSON file containing the\ncontainer's Seccomp profile.\nIf not specified, no Seccomp profile will be used.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub seccomp_profile_path: ::std::option::Option<::std::string::String>,
    #[doc = "SelinuxProcessLabel is the process label the container will use.\nIf SELinux is enabled and this is not specified, a label will be\nautomatically generated if not specified.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub selinux_opts: ::std::vec::Vec<::std::string::String>,
    #[doc = "Umask is the umask the init process of the container will be run with."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub umask: ::std::option::Option<::std::string::String>,
    #[doc = "Unmask a path in the container. Some paths are masked by default,\npreventing them from being accessed within the container; this undoes\nthat masking. If ALL is passed, all paths will be unmasked.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub unmask: ::std::vec::Vec<::std::string::String>,
    #[doc = "User is the user the container will be run as.\nCan be given as a UID or a username; if a username, it will be\nresolved within the container, using the container's /etc/passwd.\nIf unset, the container will be run as root.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub user: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub userns: ::std::option::Option<Namespace>,
}
#[doc = "ContainerSize holds the size of the container's root filesystem and top\nread-write layer."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ContainerSize {
    #[serde(
        rename = "rootFsSize",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub root_fs_size: ::std::option::Option<i64>,
    #[serde(
        rename = "rwSize",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub rw_size: ::std::option::Option<i64>,
}
#[doc = "ContainerState stores container's running state\nit's part of ContainerJSONBase and will return by \"inspect\" command"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ContainerState {
    #[serde(
        rename = "Dead",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub dead: ::std::option::Option<bool>,
    #[serde(
        rename = "Error",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub error: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "ExitCode",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub exit_code: ::std::option::Option<i64>,
    #[serde(
        rename = "FinishedAt",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub finished_at: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Health",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub health: ::std::option::Option<Health>,
    #[serde(
        rename = "OOMKilled",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub oom_killed: ::std::option::Option<bool>,
    #[serde(
        rename = "Paused",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub paused: ::std::option::Option<bool>,
    #[serde(rename = "Pid", skip_serializing_if = "::std::option::Option::is_none")]
    pub pid: ::std::option::Option<i64>,
    #[serde(
        rename = "Restarting",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub restarting: ::std::option::Option<bool>,
    #[serde(
        rename = "Running",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub running: ::std::option::Option<bool>,
    #[serde(
        rename = "StartedAt",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub started_at: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Status",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub status: ::std::option::Option<::std::string::String>,
}
#[doc = "ContainerStats contains the statistics information for a running container"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ContainerStats {
    #[serde(
        rename = "AvgCPU",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub avg_cpu: ::std::option::Option<f64>,
    #[serde(
        rename = "BlockInput",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub block_input: ::std::option::Option<i64>,
    #[serde(
        rename = "BlockOutput",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub block_output: ::std::option::Option<i64>,
    #[serde(
        rename = "ContainerID",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub container_id: ::std::option::Option<::std::string::String>,
    #[serde(rename = "CPU", skip_serializing_if = "::std::option::Option::is_none")]
    pub cpu: ::std::option::Option<f64>,
    #[serde(
        rename = "CPUNano",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpu_nano: ::std::option::Option<i64>,
    #[serde(
        rename = "CPUSystemNano",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpu_system_nano: ::std::option::Option<i64>,
    #[serde(
        rename = "Duration",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub duration: ::std::option::Option<i64>,
    #[serde(
        rename = "MemLimit",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub mem_limit: ::std::option::Option<i64>,
    #[serde(
        rename = "MemPerc",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub mem_perc: ::std::option::Option<f64>,
    #[serde(
        rename = "MemUsage",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub mem_usage: ::std::option::Option<i64>,
    #[serde(
        rename = "Name",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
    #[doc = "Map of interface name to network statistics for that interface."]
    #[serde(
        rename = "Network",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub network: ::std::collections::HashMap<::std::string::String, ContainerNetworkStats>,
    #[serde(
        rename = "PerCPU",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub per_cpu: ::std::vec::Vec<i64>,
    #[serde(
        rename = "PIDs",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub pi_ds: ::std::option::Option<i64>,
    #[serde(
        rename = "SystemNano",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub system_nano: ::std::option::Option<i64>,
    #[serde(
        rename = "UpTime",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub up_time: ::std::option::Option<Duration>,
}
#[doc = "ContainerStorageConfig contains information on the storage configuration of a\ncontainer."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ContainerStorageConfig {
    #[doc = "ChrootDirs is an additional set of directories that need to be\ntreated as root directories. Standard bind mounts will be mounted\ninto paths relative to these directories.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub chroot_directories: ::std::vec::Vec<::std::string::String>,
    #[doc = "Create the working directory if it doesn't exist.\nIf unset, it doesn't create it.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub create_working_dir: ::std::option::Option<bool>,
    #[doc = "DeviceCgroupRule are device cgroup rules that allow containers\nto use additional types of devices."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub device_cgroup_rule: ::std::vec::Vec<LinuxDeviceCgroup>,
    #[doc = "Devices are devices that will be added to the container.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub devices: ::std::vec::Vec<LinuxDevice>,
    #[doc = "DevicesFrom specifies that this container will mount the device(s) from other container(s).\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub devices_from: ::std::vec::Vec<::std::string::String>,
    #[doc = "HostDeviceList is used to recreate the mounted device on inherited containers"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub host_device_list: ::std::vec::Vec<LinuxDevice>,
    #[doc = "Image is the image the container will be based on. The image will be\nused as the container's root filesystem, and its environment vars,\nvolumes, and other configuration will be applied to the container.\nConflicts with Rootfs.\nAt least one of Image or Rootfs must be specified."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub image: ::std::option::Option<::std::string::String>,
    #[doc = "ImageArch is the user-specified image architecture.\nUsed to select a different variant from a manifest list.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub image_arch: ::std::option::Option<::std::string::String>,
    #[doc = "ImageOS is the user-specified OS of the image.\nUsed to select a different variant from a manifest list.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub image_os: ::std::option::Option<::std::string::String>,
    #[doc = "ImageVariant is the user-specified image variant.\nUsed to select a different variant from a manifest list.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub image_variant: ::std::option::Option<::std::string::String>,
    #[doc = "ImageVolumeMode indicates how image volumes will be created.\nSupported modes are \"ignore\" (do not create), \"tmpfs\" (create as\ntmpfs), and \"anonymous\" (create as anonymous volumes).\nThe default if unset is anonymous.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub image_volume_mode: ::std::option::Option<::std::string::String>,
    #[doc = "Image volumes bind-mount a container-image mount into the container.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub image_volumes: ::std::vec::Vec<ImageVolume>,
    #[doc = "Init specifies that an init binary will be mounted into the\ncontainer, and will be used as PID1.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub init: ::std::option::Option<bool>,
    #[doc = "InitPath specifies the path to the init binary that will be added if\nInit is specified above. If not specified, the default set in the\nLibpod config will be used. Ignored if Init above is not set.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub init_path: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub ipcns: ::std::option::Option<Namespace>,
    #[doc = "Mounts are mounts that will be added to the container.\nThese will supersede Image Volumes and VolumesFrom volumes where\nthere are conflicts.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub mounts: ::std::vec::Vec<Mount>,
    #[doc = "Overlay volumes are named volumes that will be added to the container.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub overlay_volumes: ::std::vec::Vec<OverlayVolume>,
    #[doc = "RawImageName is the user-specified and unprocessed input referring\nto a local or a remote image.\nOptional, but strongly encouraged to be set if Image is set."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub raw_image_name: ::std::option::Option<::std::string::String>,
    #[doc = "Rootfs is the path to a directory that will be used as the\ncontainer's root filesystem. No modification will be made to the\ndirectory, it will be directly mounted into the container as root.\nConflicts with Image.\nAt least one of Image or Rootfs must be specified."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub rootfs: ::std::option::Option<::std::string::String>,
    #[doc = "RootfsMapping specifies if there are UID/GID mappings to apply to the rootfs.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub rootfs_mapping: ::std::option::Option<::std::string::String>,
    #[doc = "RootfsOverlay tells if rootfs is actually an overlay on top of base path.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub rootfs_overlay: ::std::option::Option<bool>,
    #[doc = "RootfsPropagation is the rootfs propagation mode for the container.\nIf not set, the default of rslave will be used.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub rootfs_propagation: ::std::option::Option<::std::string::String>,
    #[doc = "Secrets are the secrets that will be added to the container\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub secrets: ::std::vec::Vec<Secret>,
    #[doc = "ShmSize is the size of the tmpfs to mount in at /dev/shm, in bytes.\nConflicts with ShmSize if IpcNS is not private.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shm_size: ::std::option::Option<i64>,
    #[doc = "ShmSizeSystemd is the size of systemd-specific tmpfs mounts\nspecifically /run, /run/lock, /var/log/journal and /tmp.\nOptional"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shm_size_systemd: ::std::option::Option<i64>,
    #[doc = "StorageOpts is the container's storage options\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub storage_opts: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "Volatile specifies whether the container storage can be optimized\nat the cost of not syncing all the dirty files in memory.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub volatile: ::std::option::Option<bool>,
    #[doc = "Volumes are named volumes that will be added to the container.\nThese will supersede Image Volumes and VolumesFrom volumes where\nthere are conflicts.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub volumes: ::std::vec::Vec<NamedVolume>,
    #[doc = "VolumesFrom is a set of containers whose volumes will be added to\nthis container. The name or ID of the container must be provided, and\nmay optionally be followed by a : and then one or more\ncomma-separated options. Valid options are 'ro', 'rw', and 'z'.\nOptions will be used for all volumes sourced from the container.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub volumes_from: ::std::vec::Vec<::std::string::String>,
    #[doc = "WorkDir is the container's working directory.\nIf unset, the default, /, will be used.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub work_dir: ::std::option::Option<::std::string::String>,
}
#[doc = "ContainerStore describes the quantity of containers in the\nstore by status"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ContainerStore {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub number: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub paused: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub running: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub stopped: ::std::option::Option<i64>,
}
#[doc = "ContainerTopOKBody OK response to ContainerTop operation"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct ContainerTopOkBody {
    #[doc = "Each process running in the container, where each is process\nis an array of values corresponding to the titles."]
    #[serde(deserialize_with = "null_default", rename = "Processes")]
    pub processes: ::std::vec::Vec<::std::vec::Vec<::std::string::String>>,
    #[doc = "The ps column titles"]
    #[serde(deserialize_with = "null_default", rename = "Titles")]
    pub titles: ::std::vec::Vec<::std::string::String>,
}
#[doc = "ContainerUpdateOKBody OK response to ContainerUpdate operation"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct ContainerUpdateOkBody {
    #[doc = "warnings"]
    #[serde(deserialize_with = "null_default", rename = "Warnings")]
    pub warnings: ::std::vec::Vec<::std::string::String>,
}
#[doc = "Container update"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ContainerUpdateRequest {
    #[serde(
        rename = "BlkioDeviceReadBps",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub blkio_device_read_bps: ::std::vec::Vec<ThrottleDevice>,
    #[serde(
        rename = "BlkioDeviceReadIOps",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub blkio_device_read_i_ops: ::std::vec::Vec<ThrottleDevice>,
    #[serde(
        rename = "BlkioDeviceWriteBps",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub blkio_device_write_bps: ::std::vec::Vec<ThrottleDevice>,
    #[serde(
        rename = "BlkioDeviceWriteIOps",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub blkio_device_write_i_ops: ::std::vec::Vec<ThrottleDevice>,
    #[serde(
        rename = "BlkioWeight",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub blkio_weight: ::std::option::Option<i64>,
    #[serde(
        rename = "BlkioWeightDevice",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub blkio_weight_device: ::std::vec::Vec<WeightDevice>,
    #[doc = "Applicable to UNIX platforms"]
    #[serde(
        rename = "CgroupParent",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cgroup_parent: ::std::option::Option<::std::string::String>,
    #[doc = "Applicable to Windows"]
    #[serde(
        rename = "CpuCount",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpu_count: ::std::option::Option<i64>,
    #[serde(
        rename = "CpuPercent",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpu_percent: ::std::option::Option<i64>,
    #[serde(
        rename = "CpuPeriod",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpu_period: ::std::option::Option<i64>,
    #[serde(
        rename = "CpuQuota",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpu_quota: ::std::option::Option<i64>,
    #[serde(
        rename = "CpuRealtimePeriod",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpu_realtime_period: ::std::option::Option<i64>,
    #[serde(
        rename = "CpuRealtimeRuntime",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpu_realtime_runtime: ::std::option::Option<i64>,
    #[doc = "Applicable to all platforms"]
    #[serde(
        rename = "CpuShares",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpu_shares: ::std::option::Option<i64>,
    #[serde(
        rename = "CpusetCpus",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpuset_cpus: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "CpusetMems",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpuset_mems: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "DeviceCgroupRules",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub device_cgroup_rules: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "DeviceRequests",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub device_requests: ::std::vec::Vec<DeviceRequest>,
    #[serde(
        rename = "Devices",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub devices: ::std::vec::Vec<DeviceMapping>,
    #[serde(
        rename = "IOMaximumBandwidth",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub io_maximum_bandwidth: ::std::option::Option<i64>,
    #[serde(
        rename = "IOMaximumIOps",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub io_maximum_i_ops: ::std::option::Option<i64>,
    #[doc = "KernelMemory specifies the kernel memory limit (in bytes) for the container.\nDeprecated: kernel 5.4 deprecated kmem.limit_in_bytes."]
    #[serde(
        rename = "KernelMemory",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub kernel_memory: ::std::option::Option<i64>,
    #[serde(
        rename = "KernelMemoryTCP",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub kernel_memory_tcp: ::std::option::Option<i64>,
    #[serde(
        rename = "Memory",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub memory: ::std::option::Option<i64>,
    #[serde(
        rename = "MemoryReservation",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub memory_reservation: ::std::option::Option<i64>,
    #[serde(
        rename = "MemorySwap",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub memory_swap: ::std::option::Option<i64>,
    #[serde(
        rename = "MemorySwappiness",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub memory_swappiness: ::std::option::Option<i64>,
    #[serde(
        rename = "NanoCpus",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub nano_cpus: ::std::option::Option<i64>,
    #[serde(
        rename = "OomKillDisable",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub oom_kill_disable: ::std::option::Option<bool>,
    #[serde(
        rename = "PidsLimit",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub pids_limit: ::std::option::Option<i64>,
    #[serde(
        rename = "RestartPolicy",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub restart_policy: ::std::option::Option<RestartPolicy>,
    #[serde(
        rename = "Ulimits",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub ulimits: ::std::vec::Vec<Ulimit>,
}
#[doc = "`ContainersPruneReport`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ContainersPruneReport {
    #[serde(
        rename = "ContainersDeleted",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub containers_deleted: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "SpaceReclaimed",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub space_reclaimed: ::std::option::Option<i64>,
}
#[doc = "`ContainersPruneReportLibpod`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ContainersPruneReportLibpod {
    #[doc = "Error which occurred during prune operation (if any).\nThis field is optional and may be omitted if no error occurred."]
    #[serde(rename = "Err", skip_serializing_if = "::std::option::Option::is_none")]
    pub err: ::std::option::Option<::std::string::String>,
    #[serde(rename = "Id", skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Size",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub size: ::std::option::Option<i64>,
}
#[doc = "`CpuUsage`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct CpuUsage {
    #[serde(
        rename = "idlePercent",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub idle_percent: ::std::option::Option<f64>,
    #[serde(
        rename = "systemPercent",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub system_percent: ::std::option::Option<f64>,
    #[serde(
        rename = "userPercent",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub user_percent: ::std::option::Option<f64>,
}
#[doc = "CreateContainerConfig used when compatible endpoint creates a container"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct CreateContainerConfig {
    #[serde(
        rename = "ArgsEscaped",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub args_escaped: ::std::option::Option<bool>,
    #[serde(
        rename = "AttachStderr",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub attach_stderr: ::std::option::Option<bool>,
    #[serde(
        rename = "AttachStdin",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub attach_stdin: ::std::option::Option<bool>,
    #[serde(
        rename = "AttachStdout",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub attach_stdout: ::std::option::Option<bool>,
    #[serde(rename = "Cmd", skip_serializing_if = "::std::option::Option::is_none")]
    pub cmd: ::std::option::Option<StrSlice>,
    #[serde(
        rename = "Domainname",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub domainname: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Entrypoint",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub entrypoint: ::std::option::Option<StrSlice>,
    #[serde(
        rename = "Env",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub env: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "EnvMerge",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub env_merge: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "ExposedPorts",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub exposed_ports: ::std::option::Option<PortSet>,
    #[serde(
        rename = "Healthcheck",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub healthcheck: ::std::option::Option<HealthcheckConfig>,
    #[serde(
        rename = "HostConfig",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub host_config: ::std::option::Option<HostConfig>,
    #[serde(
        rename = "Hostname",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub hostname: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Image",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub image: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Labels",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub labels: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "Mac Address of the container.\n\nDeprecated: this field is deprecated since API v1.44. Use EndpointSettings.MacAddress instead."]
    #[serde(
        rename = "MacAddress",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub mac_address: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Name",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "NetworkDisabled",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub network_disabled: ::std::option::Option<bool>,
    #[serde(
        rename = "NetworkingConfig",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub networking_config: ::std::option::Option<NetworkingConfig>,
    #[serde(
        rename = "OnBuild",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub on_build: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "OpenStdin",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub open_stdin: ::std::option::Option<bool>,
    #[serde(
        rename = "Shell",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub shell: ::std::option::Option<StrSlice>,
    #[serde(
        rename = "StdinOnce",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub stdin_once: ::std::option::Option<bool>,
    #[serde(
        rename = "StopSignal",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub stop_signal: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "StopTimeout",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub stop_timeout: ::std::option::Option<i64>,
    #[serde(rename = "Tty", skip_serializing_if = "::std::option::Option::is_none")]
    pub tty: ::std::option::Option<bool>,
    #[serde(
        rename = "UnsetEnv",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub unset_env: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "UnsetEnvAll",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub unset_env_all: ::std::option::Option<bool>,
    #[serde(
        rename = "User",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub user: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Volumes",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub volumes: ::std::collections::HashMap<
        ::std::string::String,
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    #[serde(
        rename = "WorkingDir",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub working_dir: ::std::option::Option<::std::string::String>,
}
#[doc = "`CreateOptions`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct CreateOptions {
    #[serde(
        rename = "Attachable",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub attachable: ::std::option::Option<bool>,
    #[serde(
        rename = "ConfigFrom",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub config_from: ::std::option::Option<ConfigReference>,
    #[serde(
        rename = "ConfigOnly",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub config_only: ::std::option::Option<bool>,
    #[doc = "Name of the volume driver to use."]
    #[serde(
        rename = "Driver",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub driver: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "EnableIPv6",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub enable_i_pv6: ::std::option::Option<bool>,
    #[serde(
        rename = "Ingress",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub ingress: ::std::option::Option<bool>,
    #[serde(
        rename = "Internal",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub internal: ::std::option::Option<bool>,
    #[serde(
        rename = "IPAM",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub ipam: ::std::option::Option<Ipam>,
    #[doc = "User-defined key/value metadata."]
    #[serde(
        rename = "Labels",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub labels: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(
        rename = "Options",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub options: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(
        rename = "Scope",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub scope: ::std::option::Option<::std::string::String>,
}
#[doc = "`CreateRequest`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct CreateRequest {
    #[serde(
        rename = "Attachable",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub attachable: ::std::option::Option<bool>,
    #[doc = "Deprecated: CheckDuplicate is deprecated since API v1.44, but it defaults to true when sent by the client\npackage to older daemons."]
    #[serde(
        rename = "CheckDuplicate",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub check_duplicate: ::std::option::Option<bool>,
    #[serde(
        rename = "ConfigFrom",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub config_from: ::std::option::Option<ConfigReference>,
    #[serde(
        rename = "ConfigOnly",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub config_only: ::std::option::Option<bool>,
    #[serde(
        rename = "Driver",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub driver: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "EnableIPv6",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub enable_i_pv6: ::std::option::Option<bool>,
    #[serde(
        rename = "Ingress",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub ingress: ::std::option::Option<bool>,
    #[serde(
        rename = "Internal",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub internal: ::std::option::Option<bool>,
    #[serde(
        rename = "IPAM",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub ipam: ::std::option::Option<Ipam>,
    #[serde(
        rename = "Labels",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub labels: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(
        rename = "Name",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Options",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub options: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(
        rename = "Scope",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub scope: ::std::option::Option<::std::string::String>,
}
#[doc = "OK response to ContainerCreate operation"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct CreateResponse {
    #[doc = "The ID of the created container"]
    #[serde(rename = "Id")]
    pub id: ::std::string::String,
    #[doc = "Warnings encountered when creating the container"]
    #[serde(deserialize_with = "null_default", rename = "Warnings")]
    pub warnings: ::std::vec::Vec<::std::string::String>,
}
#[doc = "DeleteResponse delete response"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct DeleteResponse {
    #[doc = "The image ID of an image that was deleted"]
    #[serde(
        rename = "Deleted",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub deleted: ::std::option::Option<::std::string::String>,
    #[doc = "The image ID of an image that was untagged"]
    #[serde(
        rename = "Untagged",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub untagged: ::std::option::Option<::std::string::String>,
}
#[doc = "This structure provides `application/vnd.oci.descriptor.v1+json` mediatype\nwhen marshalled to JSON."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct Descriptor {
    #[doc = "Annotations contains arbitrary metadata relating to the targeted content."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub annotations: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "ArtifactType is the IANA media type of this artifact."]
    #[serde(
        rename = "artifactType",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub artifact_type: ::std::option::Option<::std::string::String>,
    #[doc = "Data is an embedding of the targeted content. This is encoded as a base64\nstring when marshalled to JSON (automatically, by encoding/json). If\npresent, Data can be used directly to avoid fetching the targeted content."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub data: ::std::vec::Vec<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub digest: ::std::option::Option<Digest>,
    #[doc = "MediaType is the media type of the object this schema refers to."]
    #[serde(
        rename = "mediaType",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub media_type: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub platform: ::std::option::Option<Platform>,
    #[doc = "Size specifies the size in bytes of the blob."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub size: ::std::option::Option<i64>,
    #[doc = "URLs specifies a list of URLs from which this object MAY be downloaded"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub urls: ::std::vec::Vec<::std::string::String>,
}
#[doc = "`DeviceMapping`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct DeviceMapping {
    #[serde(
        rename = "CgroupPermissions",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cgroup_permissions: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "PathInContainer",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub path_in_container: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "PathOnHost",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub path_on_host: ::std::option::Option<::std::string::String>,
}
#[doc = "Used by GPU device drivers."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct DeviceRequest {
    #[serde(
        rename = "Capabilities",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub capabilities: ::std::vec::Vec<::std::vec::Vec<::std::string::String>>,
    #[serde(
        rename = "Count",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub count: ::std::option::Option<i64>,
    #[serde(
        rename = "DeviceIDs",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub device_i_ds: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "Driver",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub driver: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Options",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub options: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
}
#[doc = "The following is an example of the contents of Digest types:\n\nsha256:7173b809ca12ec5dee4506cd86be934c4596dd234ee82c0662eac04a8c2c71dc\n\nThis allows to abstract the digest behind this type and work only in those\nterms."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
#[serde(transparent)]
pub struct Digest(pub ::std::string::String);
impl ::std::ops::Deref for Digest {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Digest> for ::std::string::String {
    fn from(value: Digest) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Digest {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::std::fmt::Display for Digest {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
impl ::std::str::FromStr for Digest {
    type Err = ::std::convert::Infallible;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.to_string()))
    }
}
#[doc = "DisconnectOptions represents the data to be used to disconnect a container\nfrom the network."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct DisconnectOptions {
    #[serde(
        rename = "Container",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub container: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Force",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub force: ::std::option::Option<bool>,
}
#[doc = "DistributionInfo describes the host distribution for libpod"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct DistributionInfo {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub codename: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub distribution: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub variant: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub version: ::std::option::Option<::std::string::String>,
}
#[doc = "`DnsNetworkInfo`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct DnsNetworkInfo {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub package: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub path: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub version: ::std::option::Option<::std::string::String>,
}
#[doc = "`Driver`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct Driver {
    #[serde(
        rename = "Name",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Options",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub options: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
}
#[doc = "DriverData handles the data for a storage driver"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct DriverData {
    #[serde(
        rename = "Data",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub data: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(
        rename = "Name",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
}
#[doc = "A Duration represents the elapsed time between two instants\nas an int64 nanosecond count. The representation limits the\nlargest representable duration to approximately 290 years."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Duration(pub i64);
impl ::std::ops::Deref for Duration {
    type Target = i64;
    fn deref(&self) -> &i64 {
        &self.0
    }
}
impl ::std::convert::From<Duration> for i64 {
    fn from(value: Duration) -> Self {
        value.0
    }
}
impl ::std::convert::From<i64> for Duration {
    fn from(value: i64) -> Self {
        Self(value)
    }
}
impl ::std::fmt::Display for Duration {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
impl ::std::str::FromStr for Duration {
    type Err = <i64 as ::std::str::FromStr>::Err;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.parse()?))
    }
}
#[doc = "EndpointIPAMConfig represents IPAM configurations for the endpoint"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct EndpointIpamConfig {
    #[serde(
        rename = "IPv4Address",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub i_pv4_address: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "IPv6Address",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub i_pv6_address: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "LinkLocalIPs",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub link_local_i_ps: ::std::vec::Vec<::std::string::String>,
}
#[doc = "EndpointResource contains network resources allocated and used for a\ncontainer in a network."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct EndpointResource {
    #[serde(
        rename = "EndpointID",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub endpoint_id: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "IPv4Address",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub i_pv4_address: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "IPv6Address",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub i_pv6_address: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "MacAddress",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub mac_address: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Name",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
}
#[doc = "EndpointSettings stores the network endpoint details"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct EndpointSettings {
    #[serde(
        rename = "Aliases",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub aliases: ::std::vec::Vec<::std::string::String>,
    #[doc = "DNSNames holds all the (non fully qualified) DNS names associated to this endpoint. First entry is used to\ngenerate PTR records."]
    #[serde(
        rename = "DNSNames",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub dns_names: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "DriverOpts",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub driver_opts: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(
        rename = "EndpointID",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub endpoint_id: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Gateway",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub gateway: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "GlobalIPv6Address",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub global_i_pv6_address: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "GlobalIPv6PrefixLen",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub global_i_pv6_prefix_len: ::std::option::Option<i64>,
    #[serde(
        rename = "IPv6Gateway",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub i_pv6_gateway: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "IPAddress",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub ip_address: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "IPPrefixLen",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub ip_prefix_len: ::std::option::Option<i64>,
    #[serde(
        rename = "IPAMConfig",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub ipam_config: ::std::option::Option<EndpointIpamConfig>,
    #[serde(
        rename = "Links",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub links: ::std::vec::Vec<::std::string::String>,
    #[doc = "MacAddress may be used to specify a MAC address when the container is created.\nOnce the container is running, it becomes operational data (it may contain a\ngenerated address)."]
    #[serde(
        rename = "MacAddress",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub mac_address: ::std::option::Option<::std::string::String>,
    #[doc = "Operational data"]
    #[serde(
        rename = "NetworkID",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub network_id: ::std::option::Option<::std::string::String>,
}
#[doc = "ErrorModel is used in remote connections with podman"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ErrorModel {
    #[doc = "API root cause formatted for automated parsing"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cause: ::std::option::Option<::std::string::String>,
    #[doc = "human error message, formatted for a human to read"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub message: ::std::option::Option<::std::string::String>,
    #[doc = "HTTP response code"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub response: ::std::option::Option<i64>,
}
#[doc = "`ErrorResponse`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct ErrorResponse {
    #[doc = "The error message."]
    pub message: ::std::string::String,
}
#[doc = "The bits have the same definition on all systems, so that\ninformation about files can be moved from one system\nto another portably. Not all bits apply to all systems.\nThe only required bit is [ModeDir] for directories."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct FileMode(pub i64);
impl ::std::ops::Deref for FileMode {
    type Target = i64;
    fn deref(&self) -> &i64 {
        &self.0
    }
}
impl ::std::convert::From<FileMode> for i64 {
    fn from(value: FileMode) -> Self {
        value.0
    }
}
impl ::std::convert::From<i64> for FileMode {
    fn from(value: i64) -> Self {
        Self(value)
    }
}
impl ::std::fmt::Display for FileMode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
impl ::std::str::FromStr for FileMode {
    type Err = <i64 as ::std::str::FromStr>::Err;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.parse()?))
    }
}
#[doc = "`FilesystemChange`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct FilesystemChange {
    #[serde(rename = "Kind")]
    pub kind: ChangeType,
    #[doc = "Path to file or directory that has changed."]
    #[serde(rename = "Path")]
    pub path: ::std::string::String,
}
#[doc = "GraphDriverData Information about the storage driver used to store the container's and\nimage's filesystem."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct GraphDriverData {
    #[doc = "Low-level storage metadata, provided as key/value pairs.\n\nThis information is driver-specific, and depends on the storage-driver\nin use, and should be used for informational purposes only."]
    #[serde(deserialize_with = "null_default", rename = "Data")]
    pub data: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "Name of the storage driver."]
    #[serde(rename = "Name")]
    pub name: ::std::string::String,
}
#[doc = "`HardwareAddr`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct HardwareAddr(pub ::std::vec::Vec<i64>);
impl ::std::ops::Deref for HardwareAddr {
    type Target = ::std::vec::Vec<i64>;
    fn deref(&self) -> &::std::vec::Vec<i64> {
        &self.0
    }
}
impl ::std::convert::From<HardwareAddr> for ::std::vec::Vec<i64> {
    fn from(value: HardwareAddr) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::vec::Vec<i64>> for HardwareAddr {
    fn from(value: ::std::vec::Vec<i64>) -> Self {
        Self(value)
    }
}
#[doc = "Health stores information about the container's healthcheck results"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct Health {
    #[serde(
        rename = "FailingStreak",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub failing_streak: ::std::option::Option<i64>,
    #[serde(
        rename = "Log",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub log: ::std::vec::Vec<HealthcheckResult>,
    #[serde(
        rename = "Status",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub status: ::std::option::Option<::std::string::String>,
}
#[doc = "HealthCheckLog describes the results of a single healthcheck"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct HealthCheckLog {
    #[doc = "End time as a string"]
    #[serde(rename = "End", skip_serializing_if = "::std::option::Option::is_none")]
    pub end: ::std::option::Option<::std::string::String>,
    #[doc = "Exitcode is 0 or 1"]
    #[serde(
        rename = "ExitCode",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub exit_code: ::std::option::Option<i64>,
    #[doc = "Output is the stdout/stderr from the healthcheck command"]
    #[serde(
        rename = "Output",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub output: ::std::option::Option<::std::string::String>,
    #[doc = "Start time as string"]
    #[serde(
        rename = "Start",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub start: ::std::option::Option<::std::string::String>,
}
#[doc = "HealthCheckOnFailureAction defines how Podman reacts when a container's health\nstatus turns unhealthy."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct HealthCheckOnFailureAction(pub i64);
impl ::std::ops::Deref for HealthCheckOnFailureAction {
    type Target = i64;
    fn deref(&self) -> &i64 {
        &self.0
    }
}
impl ::std::convert::From<HealthCheckOnFailureAction> for i64 {
    fn from(value: HealthCheckOnFailureAction) -> Self {
        value.0
    }
}
impl ::std::convert::From<i64> for HealthCheckOnFailureAction {
    fn from(value: i64) -> Self {
        Self(value)
    }
}
impl ::std::fmt::Display for HealthCheckOnFailureAction {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
impl ::std::str::FromStr for HealthCheckOnFailureAction {
    type Err = <i64 as ::std::str::FromStr>::Err;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.parse()?))
    }
}
#[doc = "HealthCheckResults describes the results/logs from a healthcheck"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct HealthCheckResults {
    #[doc = "FailingStreak is the number of consecutive failed healthchecks"]
    #[serde(
        rename = "FailingStreak",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub failing_streak: ::std::option::Option<i64>,
    #[doc = "Log describes healthcheck attempts and results"]
    #[serde(
        rename = "Log",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub log: ::std::vec::Vec<HealthCheckLog>,
    #[doc = "Status starting, healthy or unhealthy"]
    #[serde(
        rename = "Status",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub status: ::std::option::Option<::std::string::String>,
}
#[doc = "`HealthcheckConfig`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct HealthcheckConfig {
    #[serde(
        rename = "Interval",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub interval: ::std::option::Option<Duration>,
    #[doc = "Retries is the number of consecutive failures needed to consider a container as unhealthy.\nZero means inherit."]
    #[serde(
        rename = "Retries",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub retries: ::std::option::Option<i64>,
    #[serde(
        rename = "StartInterval",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub start_interval: ::std::option::Option<Duration>,
    #[serde(
        rename = "StartPeriod",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub start_period: ::std::option::Option<Duration>,
    #[doc = "Test is the test to perform to check that the container is healthy.\nAn empty slice means to inherit the default.\nThe options are:\n{} : inherit healthcheck\n{\"NONE\"} : disable healthcheck\n{\"CMD\", args...} : exec arguments directly\n{\"CMD-SHELL\", command} : run command with system's default shell"]
    #[serde(
        rename = "Test",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub test: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "Timeout",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub timeout: ::std::option::Option<Duration>,
}
#[doc = "HealthcheckResult stores information about a single run of a healthcheck probe"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct HealthcheckResult {
    #[serde(rename = "End", skip_serializing_if = "::std::option::Option::is_none")]
    pub end: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "ExitCode",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub exit_code: ::std::option::Option<i64>,
    #[serde(
        rename = "Output",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub output: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Start",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub start: ::std::option::Option<::std::string::String>,
}
#[doc = "`History`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct History {
    #[doc = "Author is the author of the build point."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub author: ::std::option::Option<::std::string::String>,
    #[doc = "Comment is a custom message set when creating the layer."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub comment: ::std::option::Option<::std::string::String>,
    #[doc = "Created is the combined date and time at which the layer was created, formatted as defined by RFC 3339, section 5.6."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub created: ::std::option::Option<::std::string::String>,
    #[doc = "CreatedBy is the command which created the layer."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub created_by: ::std::option::Option<::std::string::String>,
    #[doc = "EmptyLayer is used to mark if the history item created a filesystem diff."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub empty_layer: ::std::option::Option<bool>,
}
#[doc = "HistoryResponse provides details on image layers"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct HistoryResponse {
    #[serde(
        rename = "Comment",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub comment: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Created",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub created: ::std::option::Option<i64>,
    #[serde(
        rename = "CreatedBy",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub created_by: ::std::option::Option<::std::string::String>,
    #[serde(rename = "Id", skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Size",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub size: ::std::option::Option<i64>,
    #[serde(
        rename = "Tags",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub tags: ::std::vec::Vec<::std::string::String>,
}
#[doc = "HistoryResponseItem individual image layer information in response to ImageHistory operation"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct HistoryResponseItem {
    #[doc = "comment"]
    #[serde(rename = "Comment")]
    pub comment: ::std::string::String,
    #[doc = "created"]
    #[serde(rename = "Created")]
    pub created: i64,
    #[doc = "created by"]
    #[serde(rename = "CreatedBy")]
    pub created_by: ::std::string::String,
    #[doc = "Id"]
    #[serde(rename = "Id")]
    pub id: ::std::string::String,
    #[doc = "size"]
    #[serde(rename = "Size")]
    pub size: i64,
    #[doc = "tags"]
    #[serde(deserialize_with = "null_default", rename = "Tags")]
    pub tags: ::std::vec::Vec<::std::string::String>,
}
#[doc = "Here, \"non-portable\" means \"dependent of the host we are running on\".\nPortable information *should* appear in Config."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct HostConfig {
    #[serde(
        rename = "Annotations",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub annotations: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(
        rename = "AutoRemove",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub auto_remove: ::std::option::Option<bool>,
    #[doc = "Applicable to all platforms"]
    #[serde(
        rename = "Binds",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub binds: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "BlkioDeviceReadBps",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub blkio_device_read_bps: ::std::vec::Vec<ThrottleDevice>,
    #[serde(
        rename = "BlkioDeviceReadIOps",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub blkio_device_read_i_ops: ::std::vec::Vec<ThrottleDevice>,
    #[serde(
        rename = "BlkioDeviceWriteBps",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub blkio_device_write_bps: ::std::vec::Vec<ThrottleDevice>,
    #[serde(
        rename = "BlkioDeviceWriteIOps",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub blkio_device_write_i_ops: ::std::vec::Vec<ThrottleDevice>,
    #[serde(
        rename = "BlkioWeight",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub blkio_weight: ::std::option::Option<i64>,
    #[serde(
        rename = "BlkioWeightDevice",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub blkio_weight_device: ::std::vec::Vec<WeightDevice>,
    #[serde(
        rename = "CapAdd",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cap_add: ::std::option::Option<StrSlice>,
    #[serde(
        rename = "CapDrop",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cap_drop: ::std::option::Option<StrSlice>,
    #[serde(
        rename = "Cgroup",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cgroup: ::std::option::Option<CgroupSpec>,
    #[doc = "Applicable to UNIX platforms"]
    #[serde(
        rename = "CgroupParent",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cgroup_parent: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "CgroupnsMode",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cgroupns_mode: ::std::option::Option<CgroupnsMode>,
    #[serde(
        rename = "ConsoleSize",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub console_size: ::std::vec::Vec<i64>,
    #[serde(
        rename = "ContainerIDFile",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub container_id_file: ::std::option::Option<::std::string::String>,
    #[doc = "Applicable to Windows"]
    #[serde(
        rename = "CpuCount",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpu_count: ::std::option::Option<i64>,
    #[serde(
        rename = "CpuPercent",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpu_percent: ::std::option::Option<i64>,
    #[serde(
        rename = "CpuPeriod",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpu_period: ::std::option::Option<i64>,
    #[serde(
        rename = "CpuQuota",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpu_quota: ::std::option::Option<i64>,
    #[serde(
        rename = "CpuRealtimePeriod",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpu_realtime_period: ::std::option::Option<i64>,
    #[serde(
        rename = "CpuRealtimeRuntime",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpu_realtime_runtime: ::std::option::Option<i64>,
    #[doc = "Applicable to all platforms"]
    #[serde(
        rename = "CpuShares",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpu_shares: ::std::option::Option<i64>,
    #[serde(
        rename = "CpusetCpus",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpuset_cpus: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "CpusetMems",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpuset_mems: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "DeviceCgroupRules",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub device_cgroup_rules: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "DeviceRequests",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub device_requests: ::std::vec::Vec<DeviceRequest>,
    #[serde(
        rename = "Devices",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub devices: ::std::vec::Vec<DeviceMapping>,
    #[serde(
        rename = "Dns",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub dns: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "DnsOptions",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub dns_options: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "DnsSearch",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub dns_search: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "ExtraHosts",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub extra_hosts: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "GroupAdd",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub group_add: ::std::vec::Vec<::std::string::String>,
    #[doc = "Run a custom init inside the container, if null, use the daemon's configured settings"]
    #[serde(
        rename = "Init",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub init: ::std::option::Option<bool>,
    #[serde(
        rename = "IOMaximumBandwidth",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub io_maximum_bandwidth: ::std::option::Option<i64>,
    #[serde(
        rename = "IOMaximumIOps",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub io_maximum_i_ops: ::std::option::Option<i64>,
    #[serde(
        rename = "IpcMode",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub ipc_mode: ::std::option::Option<IpcMode>,
    #[serde(
        rename = "Isolation",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub isolation: ::std::option::Option<Isolation>,
    #[doc = "KernelMemory specifies the kernel memory limit (in bytes) for the container.\nDeprecated: kernel 5.4 deprecated kmem.limit_in_bytes."]
    #[serde(
        rename = "KernelMemory",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub kernel_memory: ::std::option::Option<i64>,
    #[serde(
        rename = "KernelMemoryTCP",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub kernel_memory_tcp: ::std::option::Option<i64>,
    #[serde(
        rename = "Links",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub links: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "LogConfig",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub log_config: ::std::option::Option<LogConfig>,
    #[doc = "MaskedPaths is the list of paths to be masked inside the container (this overrides the default set of paths)"]
    #[serde(
        rename = "MaskedPaths",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub masked_paths: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "Memory",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub memory: ::std::option::Option<i64>,
    #[serde(
        rename = "MemoryReservation",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub memory_reservation: ::std::option::Option<i64>,
    #[serde(
        rename = "MemorySwap",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub memory_swap: ::std::option::Option<i64>,
    #[serde(
        rename = "MemorySwappiness",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub memory_swappiness: ::std::option::Option<i64>,
    #[doc = "Mounts specs used by the container"]
    #[serde(
        rename = "Mounts",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub mounts: ::std::vec::Vec<Mount>,
    #[serde(
        rename = "NanoCpus",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub nano_cpus: ::std::option::Option<i64>,
    #[serde(
        rename = "NetworkMode",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub network_mode: ::std::option::Option<NetworkMode>,
    #[serde(
        rename = "OomKillDisable",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub oom_kill_disable: ::std::option::Option<bool>,
    #[serde(
        rename = "OomScoreAdj",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub oom_score_adj: ::std::option::Option<i64>,
    #[serde(
        rename = "PidMode",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub pid_mode: ::std::option::Option<PidMode>,
    #[serde(
        rename = "PidsLimit",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub pids_limit: ::std::option::Option<i64>,
    #[serde(
        rename = "PortBindings",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub port_bindings: ::std::option::Option<PortMap>,
    #[serde(
        rename = "Privileged",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub privileged: ::std::option::Option<bool>,
    #[serde(
        rename = "PublishAllPorts",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub publish_all_ports: ::std::option::Option<bool>,
    #[doc = "ReadonlyPaths is the list of paths to be set as read-only inside the container (this overrides the default set of paths)"]
    #[serde(
        rename = "ReadonlyPaths",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub readonly_paths: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "ReadonlyRootfs",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub readonly_rootfs: ::std::option::Option<bool>,
    #[serde(
        rename = "RestartPolicy",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub restart_policy: ::std::option::Option<RestartPolicy>,
    #[serde(
        rename = "Runtime",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub runtime: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "SecurityOpt",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub security_opt: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "ShmSize",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub shm_size: ::std::option::Option<i64>,
    #[serde(
        rename = "StorageOpt",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub storage_opt: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(
        rename = "Sysctls",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub sysctls: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(
        rename = "Tmpfs",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub tmpfs: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(
        rename = "Ulimits",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub ulimits: ::std::vec::Vec<Ulimit>,
    #[serde(
        rename = "UsernsMode",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub userns_mode: ::std::option::Option<UsernsMode>,
    #[serde(
        rename = "UTSMode",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub uts_mode: ::std::option::Option<UtsMode>,
    #[serde(
        rename = "VolumeDriver",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub volume_driver: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "VolumesFrom",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub volumes_from: ::std::vec::Vec<::std::string::String>,
}
#[doc = "HostInfo describes the libpod host"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct HostInfo {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub arch: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "buildahVersion",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub buildah_version: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "cgroupControllers",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub cgroup_controllers: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "cgroupManager",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cgroup_manager: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "cgroupVersion",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cgroup_version: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub conmon: ::std::option::Option<ConmonInfo>,
    #[serde(
        rename = "cpuUtilization",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpu_utilization: ::std::option::Option<CpuUsage>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cpus: ::std::option::Option<i64>,
    #[serde(
        rename = "databaseBackend",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub database_backend: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub distribution: ::std::option::Option<DistributionInfo>,
    #[serde(
        rename = "eventLogger",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub event_logger: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "freeLocks",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub free_locks: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub hostname: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "idMappings",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub id_mappings: ::std::option::Option<IdMappings>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub kernel: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub linkmode: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "logDriver",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub log_driver: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "memFree",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub mem_free: ::std::option::Option<i64>,
    #[serde(
        rename = "memTotal",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub mem_total: ::std::option::Option<i64>,
    #[serde(
        rename = "networkBackend",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub network_backend: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "networkBackendInfo",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub network_backend_info: ::std::option::Option<NetworkInfo>,
    #[serde(
        rename = "ociRuntime",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub oci_runtime: ::std::option::Option<OciRuntimeInfo>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub os: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub pasta: ::std::option::Option<PastaInfo>,
    #[serde(
        rename = "remoteSocket",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub remote_socket: ::std::option::Option<RemoteSocket>,
    #[doc = "RootlessNetworkCmd returns the default rootless network command (slirp4netns or pasta)"]
    #[serde(
        rename = "rootlessNetworkCmd",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub rootless_network_cmd: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "runtimeInfo",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::serde_json::Map::is_empty"
    )]
    pub runtime_info: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub security: ::std::option::Option<SecurityInfo>,
    #[doc = "ServiceIsRemote is true when the podman/libpod service is remote to the client"]
    #[serde(
        rename = "serviceIsRemote",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub service_is_remote: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub slirp4netns: ::std::option::Option<SlirpInfo>,
    #[serde(
        rename = "swapFree",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub swap_free: ::std::option::Option<i64>,
    #[serde(
        rename = "swapTotal",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub swap_total: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub uptime: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub variant: ::std::option::Option<::std::string::String>,
}
#[doc = "IDMap contains a single entry for user namespace range remapping. An array\nof IDMap entries represents the structure that will be provided to the Linux\nkernel for creating a user namespace."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct IdMap {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub container_id: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub host_id: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub size: ::std::option::Option<i64>,
}
#[doc = "IDMappingOptions are used for specifying how ID mapping should be set up for\na layer or container."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct IdMappingOptions {
    #[serde(
        rename = "AutoUserNs",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub auto_user_ns: ::std::option::Option<bool>,
    #[serde(
        rename = "AutoUserNsOpts",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub auto_user_ns_opts: ::std::option::Option<AutoUserNsOptions>,
    #[serde(
        rename = "GIDMap",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub gid_map: ::std::vec::Vec<IdMap>,
    #[serde(
        rename = "HostGIDMapping",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub host_gid_mapping: ::std::option::Option<bool>,
    #[doc = "UIDMap and GIDMap are used for setting up a layer's root filesystem\nfor use inside of a user namespace where ID mapping is being used.\nIf HostUIDMapping/HostGIDMapping is true, no mapping of the\nrespective type will be used.  Otherwise, if UIDMap and/or GIDMap\ncontain at least one mapping, one or both will be used.  By default,\nif neither of those conditions apply, if the layer has a parent\nlayer, the parent layer's mapping will be used, and if it does not\nhave a parent layer, the mapping which was passed to the Store\nobject when it was initialized will be used."]
    #[serde(
        rename = "HostUIDMapping",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub host_uid_mapping: ::std::option::Option<bool>,
    #[serde(
        rename = "UIDMap",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub uid_map: ::std::vec::Vec<IdMap>,
}
#[doc = "IDMappings describe the GID and UID mappings"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct IdMappings {
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub gidmap: ::std::vec::Vec<IdMap>,
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub uidmap: ::std::vec::Vec<IdMap>,
}
#[doc = "IDResponse Response to an API call that returns just an Id"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct IdResponse {
    #[doc = "The id of the newly created object."]
    #[serde(rename = "Id")]
    pub id: ::std::string::String,
}
#[doc = "`ImageConfig`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ImageConfig {
    #[doc = "ArgsEscaped\n\nDeprecated: This field is present only for legacy compatibility with\nDocker and should not be used by new image builders.  It is used by Docker\nfor Windows images to indicate that the `Entrypoint` or `Cmd` or both,\ncontains only a single element array, that is a pre-escaped, and combined\ninto a single string `CommandLine`. If `true` the value in `Entrypoint` or\n`Cmd` should be used as-is to avoid double escaping.\nhttps://github.com/opencontainers/image-spec/pull/892"]
    #[serde(
        rename = "ArgsEscaped",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub args_escaped: ::std::option::Option<bool>,
    #[doc = "Cmd defines the default arguments to the entrypoint of the container."]
    #[serde(
        rename = "Cmd",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub cmd: ::std::vec::Vec<::std::string::String>,
    #[doc = "Entrypoint defines a list of arguments to use as the command to execute when the container starts."]
    #[serde(
        rename = "Entrypoint",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub entrypoint: ::std::vec::Vec<::std::string::String>,
    #[doc = "Env is a list of environment variables to be used in a container."]
    #[serde(
        rename = "Env",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub env: ::std::vec::Vec<::std::string::String>,
    #[doc = "ExposedPorts a set of ports to expose from a container running this image."]
    #[serde(
        rename = "ExposedPorts",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub exposed_ports: ::std::collections::HashMap<
        ::std::string::String,
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    #[doc = "Labels contains arbitrary metadata for the container."]
    #[serde(
        rename = "Labels",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub labels: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "StopSignal contains the system call signal that will be sent to the container to exit."]
    #[serde(
        rename = "StopSignal",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub stop_signal: ::std::option::Option<::std::string::String>,
    #[doc = "User defines the username or UID which the process in the container should run as."]
    #[serde(
        rename = "User",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub user: ::std::option::Option<::std::string::String>,
    #[doc = "Volumes is a set of directories describing where the process is likely write data specific to a container instance."]
    #[serde(
        rename = "Volumes",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub volumes: ::std::collections::HashMap<
        ::std::string::String,
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    #[doc = "WorkingDir sets the current working directory of the entrypoint process in the container."]
    #[serde(
        rename = "WorkingDir",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub working_dir: ::std::option::Option<::std::string::String>,
}
#[doc = "`ImageData`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ImageData {
    #[serde(
        rename = "Annotations",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub annotations: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(
        rename = "Architecture",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub architecture: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Author",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub author: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Comment",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub comment: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Config",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub config: ::std::option::Option<ImageConfig>,
    #[serde(
        rename = "Created",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub created: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Digest",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub digest: ::std::option::Option<Digest>,
    #[serde(
        rename = "GraphDriver",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub graph_driver: ::std::option::Option<DriverData>,
    #[serde(
        rename = "Healthcheck",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub healthcheck: ::std::option::Option<Schema2HealthConfig>,
    #[serde(
        rename = "History",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub history: ::std::vec::Vec<History>,
    #[serde(rename = "Id", skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Labels",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub labels: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(
        rename = "ManifestType",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub manifest_type: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "NamesHistory",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub names_history: ::std::vec::Vec<::std::string::String>,
    #[serde(rename = "Os", skip_serializing_if = "::std::option::Option::is_none")]
    pub os: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Parent",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub parent: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "RepoDigests",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub repo_digests: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "RepoTags",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub repo_tags: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "RootFS",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub root_fs: ::std::option::Option<RootFs>,
    #[serde(
        rename = "Size",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub size: ::std::option::Option<i64>,
    #[serde(
        rename = "User",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub user: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Version",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub version: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "VirtualSize",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub virtual_size: ::std::option::Option<i64>,
}
#[doc = "`ImageImportReport`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ImageImportReport {
    #[serde(rename = "Id", skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
}
#[doc = "`ImageInspect`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ImageInspect {
    #[doc = "Architecture is the hardware CPU architecture that the image runs on."]
    #[serde(
        rename = "Architecture",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub architecture: ::std::option::Option<::std::string::String>,
    #[doc = "Author is the name of the author that was specified when committing the\nimage, or as specified through MAINTAINER (deprecated) in the Dockerfile."]
    #[serde(
        rename = "Author",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub author: ::std::option::Option<::std::string::String>,
    #[doc = "Comment is an optional message that can be set when committing or\nimporting the image."]
    #[serde(
        rename = "Comment",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub comment: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Config",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub config: ::std::option::Option<Config>,
    #[doc = "Container is for backwards compat but is basically unused"]
    #[serde(
        rename = "Container",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub container: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "ContainerConfig",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub container_config: ::std::option::Option<Config>,
    #[doc = "Created is the date and time at which the image was created, formatted in\nRFC 3339 nano-seconds (time.RFC3339Nano).\n\nThis information is only available if present in the image,\nand omitted otherwise."]
    #[serde(
        rename = "Created",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub created: ::std::option::Option<::std::string::String>,
    #[doc = "DockerVersion is the version of Docker that was used to build the image.\n\nDepending on how the image was created, this field may be empty."]
    #[serde(
        rename = "DockerVersion",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub docker_version: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "GraphDriver",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub graph_driver: ::std::option::Option<GraphDriverData>,
    #[doc = "ID is the content-addressable ID of an image.\n\nThis identifier is a content-addressable digest calculated from the\nimage's configuration (which includes the digests of layers used by\nthe image).\n\nNote that this digest differs from the `RepoDigests` below, which\nholds digests of image manifests that reference the image."]
    #[serde(rename = "Id", skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Metadata",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub metadata: ::std::option::Option<Metadata>,
    #[doc = "OS is the Operating System the image is built to run on."]
    #[serde(rename = "Os", skip_serializing_if = "::std::option::Option::is_none")]
    pub os: ::std::option::Option<::std::string::String>,
    #[doc = "OsVersion is the version of the Operating System the image is built to\nrun on (especially for Windows)."]
    #[serde(
        rename = "OsVersion",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub os_version: ::std::option::Option<::std::string::String>,
    #[doc = "Parent is the ID of the parent image.\n\nDepending on how the image was created, this field may be empty and\nis only set for images that were built/created locally. This field\nis empty if the image was pulled from an image registry."]
    #[serde(
        rename = "Parent",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub parent: ::std::option::Option<::std::string::String>,
    #[doc = "RepoDigests is a list of content-addressable digests of locally available\nimage manifests that the image is referenced from. Multiple manifests can\nrefer to the same image.\n\nThese digests are usually only available if the image was either pulled\nfrom a registry, or if the image was pushed to a registry, which is when\nthe manifest is generated and its digest calculated."]
    #[serde(
        rename = "RepoDigests",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub repo_digests: ::std::vec::Vec<::std::string::String>,
    #[doc = "RepoTags is a list of image names/tags in the local image cache that\nreference this image.\n\nMultiple image tags can refer to the same image, and this list may be\nempty if no tags reference the image, in which case the image is\n\"untagged\", in which case it can still be referenced by its ID."]
    #[serde(
        rename = "RepoTags",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub repo_tags: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "RootFS",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub root_fs: ::std::option::Option<RootFs>,
    #[doc = "Size is the total size of the image including all layers it is composed of."]
    #[serde(
        rename = "Size",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub size: ::std::option::Option<i64>,
    #[doc = "Variant is the CPU architecture variant (presently ARM-only)."]
    #[serde(
        rename = "Variant",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub variant: ::std::option::Option<::std::string::String>,
    #[doc = "VirtualSize is the total size of the image including all layers it is\ncomposed of.\n\nDeprecated: this field is omitted in API v1.44, but kept for backward compatibility. Use Size instead."]
    #[serde(
        rename = "VirtualSize",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub virtual_size: ::std::option::Option<i64>,
}
#[doc = "`ImageLoadReport`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ImageLoadReport {
    #[serde(
        rename = "Names",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub names: ::std::vec::Vec<::std::string::String>,
}
#[doc = "`ImageProperties`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct ImageProperties {
    #[doc = "Containers is an array containing the IDs of the containers that are\nusing this image."]
    #[serde(deserialize_with = "null_default", rename = "Containers")]
    pub containers: ::std::vec::Vec<::std::string::String>,
    #[serde(rename = "Platform")]
    pub platform: Platform,
    #[serde(
        rename = "Size",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub size: ::std::option::Option<ImagePropertiesSize>,
}
#[doc = "`ImagePropertiesSize`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct ImagePropertiesSize {
    #[doc = "Unpacked is the size (in bytes) of the locally unpacked\n(uncompressed) image content that's directly usable by the containers\nrunning this image.\nIt's independent of the distributable content - e.g.\nthe image might still have an unpacked data that's still used by\nsome container even when the distributable/compressed content is\nalready gone."]
    #[serde(rename = "Unpacked")]
    pub unpacked: i64,
}
#[doc = "ImageStore describes the image store.  Right now only the number\nof images present"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ImageStore {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub number: ::std::option::Option<i64>,
}
#[doc = "`ImageTreeReport`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ImageTreeReport {
    #[serde(
        rename = "Tree",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub tree: ::std::option::Option<::std::string::String>,
}
#[doc = "ImageVolume is a volume based on a container image.  The container image is\nfirst mounted on the host and is then bind-mounted into the container.  An\nImageVolume is always mounted read-only."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ImageVolume {
    #[doc = "Destination is the absolute path of the mount in the container."]
    #[serde(
        rename = "Destination",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub destination: ::std::option::Option<::std::string::String>,
    #[doc = "ReadWrite sets the volume writable."]
    #[serde(
        rename = "ReadWrite",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub read_write: ::std::option::Option<bool>,
    #[doc = "Source is the source of the image volume.  The image can be referred\nto by name and by ID."]
    #[serde(
        rename = "Source",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub source: ::std::option::Option<::std::string::String>,
    #[doc = "SubPath mounts a particular path within the image.\nIf empty, the whole image is mounted."]
    #[serde(
        rename = "subPath",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub sub_path: ::std::option::Option<::std::string::String>,
}
#[doc = "Info contains information about the Volume as a whole as provided by\nthe CSI storage plugin."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct Info {
    #[doc = "AccessibleTopology is the topology this volume is actually accessible\nfrom."]
    #[serde(
        rename = "AccessibleTopology",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub accessible_topology: ::std::vec::Vec<Topology>,
    #[doc = "CapacityBytes is the capacity of the volume in bytes. A value of 0\nindicates that the capacity is unknown."]
    #[serde(
        rename = "CapacityBytes",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub capacity_bytes: ::std::option::Option<i64>,
    #[doc = "VolumeContext is the context originating from the CSI storage plugin\nwhen the Volume is created."]
    #[serde(
        rename = "VolumeContext",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub volume_context: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "VolumeID is the ID of the Volume as seen by the CSI storage plugin. This\nis distinct from the Volume's Swarm ID, which is the ID used by all of\nthe Docker Engine to refer to the Volume. If this field is blank, then\nthe Volume has not been successfully created yet."]
    #[serde(
        rename = "VolumeID",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub volume_id: ::std::option::Option<::std::string::String>,
}
#[doc = "`Inspect`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct Inspect {
    #[serde(
        rename = "Attachable",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub attachable: ::std::option::Option<bool>,
    #[serde(
        rename = "ConfigFrom",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub config_from: ::std::option::Option<ConfigReference>,
    #[serde(
        rename = "ConfigOnly",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub config_only: ::std::option::Option<bool>,
    #[serde(
        rename = "Containers",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub containers: ::std::collections::HashMap<::std::string::String, EndpointResource>,
    #[serde(
        rename = "Created",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub created: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Driver",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub driver: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "EnableIPv6",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub enable_i_pv6: ::std::option::Option<bool>,
    #[serde(rename = "Id", skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Ingress",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub ingress: ::std::option::Option<bool>,
    #[serde(
        rename = "Internal",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub internal: ::std::option::Option<bool>,
    #[serde(
        rename = "IPAM",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub ipam: ::std::option::Option<Ipam>,
    #[serde(
        rename = "Labels",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub labels: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(
        rename = "Name",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Options",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub options: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(
        rename = "Peers",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub peers: ::std::vec::Vec<PeerInfo>,
    #[serde(
        rename = "Scope",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub scope: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Services",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub services: ::std::collections::HashMap<::std::string::String, ServiceInfo>,
}
#[doc = "InspectAdditionalNetwork holds information about non-default networks the\ncontainer has been connected to.\nAs with InspectNetworkSettings, many fields are unused and maintained only\nfor compatibility with Docker."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct InspectAdditionalNetwork {
    #[doc = "AdditionalMacAddresses is a set of additional MAC Addresses beyond\nthe first. CNI may configure more than one interface for a single\nnetwork, which can cause this."]
    #[serde(
        rename = "AdditionalMACAddresses",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub additional_mac_addresses: ::std::vec::Vec<::std::string::String>,
    #[doc = "Aliases are any network aliases the container has in this network."]
    #[serde(
        rename = "Aliases",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub aliases: ::std::vec::Vec<::std::string::String>,
    #[doc = "DriverOpts is presently unused and maintained exclusively for\ncompatibility."]
    #[serde(
        rename = "DriverOpts",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub driver_opts: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "EndpointID is unused, maintained exclusively for compatibility."]
    #[serde(
        rename = "EndpointID",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub endpoint_id: ::std::option::Option<::std::string::String>,
    #[doc = "Gateway is the IP address of the gateway this network will use."]
    #[serde(
        rename = "Gateway",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub gateway: ::std::option::Option<::std::string::String>,
    #[doc = "GlobalIPv6Address is the global-scope IPv6 Address for this network."]
    #[serde(
        rename = "GlobalIPv6Address",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub global_i_pv6_address: ::std::option::Option<::std::string::String>,
    #[doc = "GlobalIPv6PrefixLen is the length of the subnet mask of this network."]
    #[serde(
        rename = "GlobalIPv6PrefixLen",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub global_i_pv6_prefix_len: ::std::option::Option<i64>,
    #[doc = "IPv6Gateway is the IPv6 gateway this network will use."]
    #[serde(
        rename = "IPv6Gateway",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub i_pv6_gateway: ::std::option::Option<::std::string::String>,
    #[doc = "IPAddress is the IP address for this network."]
    #[serde(
        rename = "IPAddress",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub ip_address: ::std::option::Option<::std::string::String>,
    #[doc = "IPPrefixLen is the length of the subnet mask of this network."]
    #[serde(
        rename = "IPPrefixLen",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub ip_prefix_len: ::std::option::Option<i64>,
    #[doc = "IPAMConfig is presently unused and maintained exclusively for\ncompatibility."]
    #[serde(
        rename = "IPAMConfig",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub ipam_config: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "Links is presently unused and maintained exclusively for\ncompatibility."]
    #[serde(
        rename = "Links",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub links: ::std::vec::Vec<::std::string::String>,
    #[doc = "MacAddress is the MAC address for the interface in this network."]
    #[serde(
        rename = "MacAddress",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub mac_address: ::std::option::Option<::std::string::String>,
    #[doc = "Name of the network we're connecting to."]
    #[serde(
        rename = "NetworkID",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub network_id: ::std::option::Option<::std::string::String>,
    #[doc = "SecondaryIPv6Addresses is a list of extra IPv6 Addresses that the\ncontainer has been assigned in this network."]
    #[serde(
        rename = "SecondaryIPv6Addresses",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub secondary_i_pv6_addresses: ::std::vec::Vec<Address>,
    #[doc = "SecondaryIPAddresses is a list of extra IP Addresses that the\ncontainer has been assigned in this network."]
    #[serde(
        rename = "SecondaryIPAddresses",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub secondary_ip_addresses: ::std::vec::Vec<Address>,
}
#[doc = "InspectBlkioThrottleDevice holds information about a speed cap for a device\nnode. This cap applies to a specific operation (read, write, etc) on the given\nnode."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct InspectBlkioThrottleDevice {
    #[doc = "Path is the path to the device this applies to."]
    #[serde(
        rename = "Path",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub path: ::std::option::Option<::std::string::String>,
    #[doc = "Rate is the maximum rate. It is in either bytes per second or iops\nper second, determined by where it is used - documentation will\nindicate which is appropriate."]
    #[serde(
        rename = "Rate",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub rate: ::std::option::Option<i64>,
}
#[doc = "InspectBlkioWeightDevice holds information about the relative weight\nof an individual device node. Weights are used in the I/O scheduler to give\nrelative priority to some accesses."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct InspectBlkioWeightDevice {
    #[doc = "Path is the path to the device this applies to."]
    #[serde(
        rename = "Path",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub path: ::std::option::Option<::std::string::String>,
    #[doc = "Weight is the relative weight the scheduler will use when scheduling\nI/O."]
    #[serde(
        rename = "Weight",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub weight: ::std::option::Option<i64>,
}
#[doc = "InspectContainerConfig holds further data about how a container was initially\nconfigured."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct InspectContainerConfig {
    #[doc = "Container annotations"]
    #[serde(
        rename = "Annotations",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub annotations: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "Unused, at present"]
    #[serde(
        rename = "AttachStderr",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub attach_stderr: ::std::option::Option<bool>,
    #[doc = "Unused, at present"]
    #[serde(
        rename = "AttachStdin",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub attach_stdin: ::std::option::Option<bool>,
    #[doc = "Unused, at present"]
    #[serde(
        rename = "AttachStdout",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub attach_stdout: ::std::option::Option<bool>,
    #[doc = "ChrootDirs is an additional set of directories that need to be\ntreated as root directories. Standard bind mounts will be mounted\ninto paths relative to these directories."]
    #[serde(
        rename = "ChrootDirs",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub chroot_dirs: ::std::vec::Vec<::std::string::String>,
    #[doc = "Container command"]
    #[serde(
        rename = "Cmd",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub cmd: ::std::vec::Vec<::std::string::String>,
    #[doc = "CreateCommand is the full command plus arguments of the process the\ncontainer has been created with."]
    #[serde(
        rename = "CreateCommand",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub create_command: ::std::vec::Vec<::std::string::String>,
    #[doc = "Container domain name - unused at present"]
    #[serde(
        rename = "Domainname",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub domainname: ::std::option::Option<::std::string::String>,
    #[doc = "Container entrypoint"]
    #[serde(
        rename = "Entrypoint",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub entrypoint: ::std::vec::Vec<::std::string::String>,
    #[doc = "Container environment variables"]
    #[serde(
        rename = "Env",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub env: ::std::vec::Vec<::std::string::String>,
    #[doc = "ExposedPorts includes ports the container has exposed."]
    #[serde(
        rename = "ExposedPorts",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub exposed_ports: ::std::collections::HashMap<
        ::std::string::String,
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    #[doc = "HealthLogDestination defines the destination where the log is stored"]
    #[serde(
        rename = "HealthLogDestination",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub health_log_destination: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Healthcheck",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub healthcheck: ::std::option::Option<Schema2HealthConfig>,
    #[doc = "HealthMaxLogCount is maximum number of attempts in the HealthCheck log file.\n('0' value means an infinite number of attempts in the log file)"]
    #[serde(
        rename = "HealthcheckMaxLogCount",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub healthcheck_max_log_count: ::std::option::Option<i64>,
    #[doc = "HealthMaxLogSize is the maximum length in characters of stored HealthCheck log\n(\"0\" value means an infinite log length)"]
    #[serde(
        rename = "HealthcheckMaxLogSize",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub healthcheck_max_log_size: ::std::option::Option<i64>,
    #[doc = "HealthcheckOnFailureAction defines an action to take once the container turns unhealthy."]
    #[serde(
        rename = "HealthcheckOnFailureAction",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub healthcheck_on_failure_action: ::std::option::Option<::std::string::String>,
    #[doc = "Container hostname"]
    #[serde(
        rename = "Hostname",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub hostname: ::std::option::Option<::std::string::String>,
    #[doc = "Container image"]
    #[serde(
        rename = "Image",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub image: ::std::option::Option<::std::string::String>,
    #[doc = "Container labels"]
    #[serde(
        rename = "Labels",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub labels: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "On-build arguments - presently unused. More of Buildah's domain."]
    #[serde(
        rename = "OnBuild",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub on_build: ::std::option::Option<::std::string::String>,
    #[doc = "Whether the container leaves STDIN open"]
    #[serde(
        rename = "OpenStdin",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub open_stdin: ::std::option::Option<bool>,
    #[doc = "Passwd determines whether or not podman can add entries to /etc/passwd and /etc/group"]
    #[serde(
        rename = "Passwd",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub passwd: ::std::option::Option<bool>,
    #[doc = "SdNotifyMode is the sd-notify mode of the container."]
    #[serde(
        rename = "sdNotifyMode",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub sd_notify_mode: ::std::option::Option<::std::string::String>,
    #[doc = "SdNotifySocket is the NOTIFY_SOCKET in use by/configured for the container."]
    #[serde(
        rename = "sdNotifySocket",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub sd_notify_socket: ::std::option::Option<::std::string::String>,
    #[doc = "Secrets are the secrets mounted in the container"]
    #[serde(
        rename = "Secrets",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub secrets: ::std::vec::Vec<InspectSecret>,
    #[serde(
        rename = "StartupHealthCheck",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub startup_health_check: ::std::option::Option<StartupHealthCheck>,
    #[doc = "Whether STDIN is only left open once.\nPresently not supported by Podman, unused."]
    #[serde(
        rename = "StdinOnce",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub stdin_once: ::std::option::Option<bool>,
    #[doc = "Container stop signal"]
    #[serde(
        rename = "StopSignal",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub stop_signal: ::std::option::Option<::std::string::String>,
    #[doc = "StopTimeout is time before container is stopped when calling stop"]
    #[serde(
        rename = "StopTimeout",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub stop_timeout: ::std::option::Option<i64>,
    #[doc = "SystemdMode is whether the container is running in systemd mode. In\nsystemd mode, the container configuration is customized to optimize\nrunning systemd in the container."]
    #[serde(
        rename = "SystemdMode",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub systemd_mode: ::std::option::Option<bool>,
    #[doc = "Timeout is time before container is killed by conmon"]
    #[serde(
        rename = "Timeout",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub timeout: ::std::option::Option<i64>,
    #[doc = "Timezone is the timezone inside the container.\nLocal means it has the same timezone as the host machine"]
    #[serde(
        rename = "Timezone",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub timezone: ::std::option::Option<::std::string::String>,
    #[doc = "Whether the container creates a TTY"]
    #[serde(rename = "Tty", skip_serializing_if = "::std::option::Option::is_none")]
    pub tty: ::std::option::Option<bool>,
    #[doc = "Umask is the umask inside the container."]
    #[serde(
        rename = "Umask",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub umask: ::std::option::Option<::std::string::String>,
    #[doc = "User the container was launched with"]
    #[serde(
        rename = "User",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub user: ::std::option::Option<::std::string::String>,
    #[doc = "Unused, at present. I've never seen this field populated."]
    #[serde(
        rename = "Volumes",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub volumes: ::std::collections::HashMap<
        ::std::string::String,
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    #[doc = "Container working directory"]
    #[serde(
        rename = "WorkingDir",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub working_dir: ::std::option::Option<::std::string::String>,
}
#[doc = "InspectContainerData provides a detailed record of a container's configuration\nand state as viewed by Libpod.\nLarge portions of this structure are defined such that the output is\ncompatible with `docker inspect` JSON, but additional fields have been added\nas required to share information not in the original output."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct InspectContainerData {
    #[serde(
        rename = "AppArmorProfile",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub app_armor_profile: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Args",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub args: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "BoundingCaps",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub bounding_caps: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "Config",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub config: ::std::option::Option<InspectContainerConfig>,
    #[serde(
        rename = "ConmonPidFile",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub conmon_pid_file: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Created",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub created: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Dependencies",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub dependencies: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "Driver",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub driver: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "EffectiveCaps",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub effective_caps: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "ExecIDs",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub exec_i_ds: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "GraphDriver",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub graph_driver: ::std::option::Option<DriverData>,
    #[serde(
        rename = "HostConfig",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub host_config: ::std::option::Option<InspectContainerHostConfig>,
    #[serde(
        rename = "HostnamePath",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub hostname_path: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "HostsPath",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub hosts_path: ::std::option::Option<::std::string::String>,
    #[serde(rename = "Id", skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Image",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub image: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "ImageDigest",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub image_digest: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "ImageName",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub image_name: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "IsInfra",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_infra: ::std::option::Option<bool>,
    #[serde(
        rename = "IsService",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_service: ::std::option::Option<bool>,
    #[serde(
        rename = "KubeExitCodePropagation",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub kube_exit_code_propagation: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "lockNumber",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub lock_number: ::std::option::Option<i64>,
    #[serde(
        rename = "MountLabel",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub mount_label: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Mounts",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub mounts: ::std::vec::Vec<InspectMount>,
    #[serde(
        rename = "Name",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Namespace",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub namespace: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "NetworkSettings",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub network_settings: ::std::option::Option<InspectNetworkSettings>,
    #[serde(
        rename = "OCIConfigPath",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub oci_config_path: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "OCIRuntime",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub oci_runtime: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Path",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub path: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "PidFile",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub pid_file: ::std::option::Option<::std::string::String>,
    #[serde(rename = "Pod", skip_serializing_if = "::std::option::Option::is_none")]
    pub pod: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "ProcessLabel",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub process_label: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "ResolvConfPath",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub resolv_conf_path: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "RestartCount",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub restart_count: ::std::option::Option<i32>,
    #[serde(
        rename = "Rootfs",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub rootfs: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "SizeRootFs",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub size_root_fs: ::std::option::Option<i64>,
    #[serde(
        rename = "SizeRw",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub size_rw: ::std::option::Option<i64>,
    #[serde(
        rename = "State",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub state: ::std::option::Option<InspectContainerState>,
    #[serde(
        rename = "StaticDir",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub static_dir: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "UseImageHostname",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub use_image_hostname: ::std::option::Option<bool>,
    #[serde(
        rename = "UseImageHosts",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub use_image_hosts: ::std::option::Option<bool>,
}
#[doc = "nolint:revive,stylecheck // Field names are fixed for compatibility and cannot be changed."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct InspectContainerHostConfig {
    #[doc = "Annotations are provided to the runtime when the container is\nstarted."]
    #[serde(
        rename = "Annotations",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub annotations: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "AutoRemove is whether the container will be automatically removed on\nexiting.\nIt is not handled directly within libpod and is stored in an\nannotation."]
    #[serde(
        rename = "AutoRemove",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub auto_remove: ::std::option::Option<bool>,
    #[doc = "AutoRemoveImage is whether the container's image will be\nautomatically removed on exiting.\nIt is not handled directly within libpod and is stored in an\nannotation."]
    #[serde(
        rename = "AutoRemoveImage",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub auto_remove_image: ::std::option::Option<bool>,
    #[doc = "Binds contains an array of user-added mounts.\nBoth volume mounts and named volumes are included.\nTmpfs mounts are NOT included.\nIn 'docker inspect' this is separated into 'Binds' and 'Mounts' based\non how a mount was added. We do not make this distinction and do not\ninclude a Mounts field in inspect.\nFormat: <src>:<destination>[:<comma-separated options>]"]
    #[serde(
        rename = "Binds",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub binds: ::std::vec::Vec<::std::string::String>,
    #[doc = "BlkioDeviceReadBps is an array of I/O throttle parameters for\nindividual device nodes.\nThis specifically sets read rate cap in bytes per second for device\nnodes.\nAs with BlkioWeightDevice, we pull the path from /sys/dev, and we\ndon't guarantee the path will be identical to the original (though\nthe node will be)."]
    #[serde(
        rename = "BlkioDeviceReadBps",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub blkio_device_read_bps: ::std::vec::Vec<InspectBlkioThrottleDevice>,
    #[doc = "BlkioDeviceReadIOps is an array of I/O throttle parameters for\nindividual device nodes.\nThis specifically sets the read rate cap in iops per second for\ndevice nodes.\nAs with BlkioWeightDevice, we pull the path from /sys/dev, and we\ndon't guarantee the path will be identical to the original (though\nthe node will be)."]
    #[serde(
        rename = "BlkioDeviceReadIOps",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub blkio_device_read_i_ops: ::std::vec::Vec<InspectBlkioThrottleDevice>,
    #[doc = "BlkioDeviceWriteBps is an array of I/O throttle parameters for\nindividual device nodes.\nthis specifically sets write rate cap in bytes per second for device\nnodes.\nas with BlkioWeightDevice, we pull the path from /sys/dev, and we\ndon't guarantee the path will be identical to the original (though\nthe node will be)."]
    #[serde(
        rename = "BlkioDeviceWriteBps",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub blkio_device_write_bps: ::std::vec::Vec<InspectBlkioThrottleDevice>,
    #[doc = "BlkioDeviceWriteIOps is an array of I/O throttle parameters for\nindividual device nodes.\nThis specifically sets the write rate cap in iops per second for\ndevice nodes.\nAs with BlkioWeightDevice, we pull the path from /sys/dev, and we\ndon't guarantee the path will be identical to the original (though\nthe node will be)."]
    #[serde(
        rename = "BlkioDeviceWriteIOps",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub blkio_device_write_i_ops: ::std::vec::Vec<InspectBlkioThrottleDevice>,
    #[doc = "BlkioWeight indicates the I/O resources allocated to the container.\nIt is a relative weight in the scheduler for assigning I/O time\nversus other Cgroups."]
    #[serde(
        rename = "BlkioWeight",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub blkio_weight: ::std::option::Option<i64>,
    #[doc = "BlkioWeightDevice is an array of I/O resource priorities for\nindividual device nodes.\nUnfortunately, the spec only stores the device's Major/Minor numbers\nand not the path, which is used here.\nFortunately, the kernel provides an interface for retrieving the path\nof a given node by major:minor at /sys/dev/. However, the exact path\nin use may not be what was used in the original CLI invocation -\nthough it is guaranteed that the device node will be the same, and\nusing the given path will be functionally identical."]
    #[serde(
        rename = "BlkioWeightDevice",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub blkio_weight_device: ::std::vec::Vec<InspectBlkioWeightDevice>,
    #[doc = "CapAdd is a list of capabilities added to the container.\nIt is not directly stored by Libpod, and instead computed from the\ncapabilities listed in the container's spec, compared against a set\nof default capabilities."]
    #[serde(
        rename = "CapAdd",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub cap_add: ::std::vec::Vec<::std::string::String>,
    #[doc = "CapDrop is a list of capabilities removed from the container.\nIt is not directly stored by libpod, and instead computed from the\ncapabilities listed in the container's spec, compared against a set\nof default capabilities."]
    #[serde(
        rename = "CapDrop",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub cap_drop: ::std::vec::Vec<::std::string::String>,
    #[doc = "Cgroup contains the container's cgroup. It is presently not\npopulated.\nTODO."]
    #[serde(
        rename = "Cgroup",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cgroup: ::std::option::Option<::std::string::String>,
    #[doc = "CgroupConf is the configuration for cgroup v2."]
    #[serde(
        rename = "CgroupConf",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub cgroup_conf: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "CgroupManager is the cgroup manager used by the container.\nAt present, allowed values are either \"cgroupfs\" or \"systemd\"."]
    #[serde(
        rename = "CgroupManager",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cgroup_manager: ::std::option::Option<::std::string::String>,
    #[doc = "CgroupMode is the configuration of the container's cgroup namespace.\nPopulated as follows:\nprivate - a cgroup namespace has been created\nhost - No cgroup namespace created\ncontainer:<id> - Using another container's cgroup namespace\nns:<path> - A path to a cgroup namespace has been specified"]
    #[serde(
        rename = "CgroupMode",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cgroup_mode: ::std::option::Option<::std::string::String>,
    #[doc = "CgroupParent is the Cgroup parent of the container.\nOnly set if not default."]
    #[serde(
        rename = "CgroupParent",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cgroup_parent: ::std::option::Option<::std::string::String>,
    #[doc = "Cgroups contains the container's Cgroup mode.\nAllowed values are \"default\" (container is creating Cgroups) and\n\"disabled\" (container is not creating Cgroups).\nThis is Libpod-specific and not included in `docker inspect`."]
    #[serde(
        rename = "Cgroups",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cgroups: ::std::option::Option<::std::string::String>,
    #[doc = "ConsoleSize is an array of 2 integers showing the size of the\ncontainer's console.\nIt is only set if the container is creating a terminal.\nTODO."]
    #[serde(
        rename = "ConsoleSize",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub console_size: ::std::vec::Vec<i64>,
    #[doc = "ContainerIDFile is a file created during container creation to hold\nthe ID of the created container.\nThis is not handled within libpod and is stored in an annotation."]
    #[serde(
        rename = "ContainerIDFile",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub container_id_file: ::std::option::Option<::std::string::String>,
    #[doc = "CpuCount is Windows-only and not presently implemented."]
    #[serde(
        rename = "CpuCount",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpu_count: ::std::option::Option<i64>,
    #[doc = "CpuPercent is Windows-only and not presently implemented."]
    #[serde(
        rename = "CpuPercent",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpu_percent: ::std::option::Option<i64>,
    #[doc = "CpuPeriod is the length of a CPU period in microseconds.\nIt relates directly to CpuQuota."]
    #[serde(
        rename = "CpuPeriod",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpu_period: ::std::option::Option<i64>,
    #[doc = "CpuPeriod is the amount of time (in microseconds) that a container\ncan use the CPU in every CpuPeriod."]
    #[serde(
        rename = "CpuQuota",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpu_quota: ::std::option::Option<i64>,
    #[doc = "CpuRealtimePeriod is the length of time (in microseconds) of the CPU\nrealtime period. If set to 0, no time will be allocated to realtime\ntasks."]
    #[serde(
        rename = "CpuRealtimePeriod",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpu_realtime_period: ::std::option::Option<i64>,
    #[doc = "CpuRealtimeRuntime is the length of time (in microseconds) allocated\nfor realtime tasks within every CpuRealtimePeriod."]
    #[serde(
        rename = "CpuRealtimeRuntime",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpu_realtime_runtime: ::std::option::Option<i64>,
    #[doc = "CpuShares indicates the CPU resources allocated to the container.\nIt is a relative weight in the scheduler for assigning CPU time\nversus other Cgroups."]
    #[serde(
        rename = "CpuShares",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpu_shares: ::std::option::Option<i64>,
    #[doc = "CpusetCpus is the set of CPUs that the container will execute on.\nFormatted as `0-3` or `0,2`. Default (if unset) is all CPUs."]
    #[serde(
        rename = "CpusetCpus",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpuset_cpus: ::std::option::Option<::std::string::String>,
    #[doc = "CpusetMems is the set of memory nodes the container will use.\nFormatted as `0-3` or `0,2`. Default (if unset) is all memory nodes."]
    #[serde(
        rename = "CpusetMems",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpuset_mems: ::std::option::Option<::std::string::String>,
    #[doc = "Devices is a list of device nodes that will be added to the\ncontainer.\nThese are stored in the OCI spec only as type, major, minor while we\ndisplay the host path. We convert this with /sys/dev, but we cannot\nguarantee that the host path will be identical - only that the actual\ndevice will be."]
    #[serde(
        rename = "Devices",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub devices: ::std::vec::Vec<InspectDevice>,
    #[doc = "DiskQuota is the maximum amount of disk space the container may use\n(in bytes).\nPresently not populated.\nTODO."]
    #[serde(
        rename = "DiskQuota",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub disk_quota: ::std::option::Option<i64>,
    #[doc = "Dns is a list of DNS nameservers that will be added to the\ncontainer's resolv.conf"]
    #[serde(
        rename = "Dns",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub dns: ::std::vec::Vec<::std::string::String>,
    #[doc = "DnsOptions is a list of DNS options that will be set in the\ncontainer's resolv.conf"]
    #[serde(
        rename = "DnsOptions",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub dns_options: ::std::vec::Vec<::std::string::String>,
    #[doc = "DnsSearch is a list of DNS search domains that will be set in the\ncontainer's resolv.conf"]
    #[serde(
        rename = "DnsSearch",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub dns_search: ::std::vec::Vec<::std::string::String>,
    #[doc = "ExtraHosts contains hosts that will be added to the container's\netc/hosts."]
    #[serde(
        rename = "ExtraHosts",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub extra_hosts: ::std::vec::Vec<::std::string::String>,
    #[doc = "GroupAdd contains groups that the user inside the container will be\nadded to."]
    #[serde(
        rename = "GroupAdd",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub group_add: ::std::vec::Vec<::std::string::String>,
    #[doc = "HostsFile is the base file to create the `/etc/hosts` file inside the container."]
    #[serde(
        rename = "HostsFile",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub hosts_file: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "IDMappings",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub id_mappings: ::std::option::Option<InspectIdMappings>,
    #[doc = "Init indicates whether the container has an init mounted into it."]
    #[serde(
        rename = "Init",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub init: ::std::option::Option<bool>,
    #[doc = "IntelRdtClosID defines the Intel RDT CAT Class Of Service (COS) that\nall processes of the container should run in."]
    #[serde(
        rename = "IntelRdtClosID",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub intel_rdt_clos_id: ::std::option::Option<::std::string::String>,
    #[doc = "IOMaximumBandwidth is Windows-only and not presently implemented."]
    #[serde(
        rename = "IOMaximumBandwidth",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub io_maximum_bandwidth: ::std::option::Option<i64>,
    #[doc = "IOMaximumIOps is Windows-only and not presently implemented."]
    #[serde(
        rename = "IOMaximumIOps",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub io_maximum_i_ops: ::std::option::Option<i64>,
    #[doc = "IpcMode represents the configuration of the container's IPC\nnamespace.\nPopulated as follows:\n\"\" (empty string) - Default, an IPC namespace will be created\nhost - No IPC namespace created\ncontainer:<id> - Using another container's IPC namespace\nns:<path> - A path to an IPC namespace has been specified"]
    #[serde(
        rename = "IpcMode",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub ipc_mode: ::std::option::Option<::std::string::String>,
    #[doc = "Isolation is presently unused and provided solely for Docker\ncompatibility."]
    #[serde(
        rename = "Isolation",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub isolation: ::std::option::Option<::std::string::String>,
    #[doc = "KernelMemory is the maximum amount of memory the kernel will devote\nto the container."]
    #[serde(
        rename = "KernelMemory",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub kernel_memory: ::std::option::Option<i64>,
    #[doc = "Links is unused, and provided purely for Docker compatibility."]
    #[serde(
        rename = "Links",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub links: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "LogConfig",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub log_config: ::std::option::Option<InspectLogConfig>,
    #[doc = "Memory indicates the memory resources allocated to the container.\nThis is the limit (in bytes) of RAM the container may use."]
    #[serde(
        rename = "Memory",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub memory: ::std::option::Option<i64>,
    #[doc = "MemoryReservation is the reservation (soft limit) of memory available\nto the container. Soft limits are warnings only and can be exceeded."]
    #[serde(
        rename = "MemoryReservation",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub memory_reservation: ::std::option::Option<i64>,
    #[doc = "MemorySwap is the total limit for all memory available to the\ncontainer, including swap. 0 indicates that there is no limit to the\namount of memory available."]
    #[serde(
        rename = "MemorySwap",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub memory_swap: ::std::option::Option<i64>,
    #[doc = "MemorySwappiness is the willingness of the kernel to page container\nmemory to swap. It is an integer from 0 to 100, with low numbers\nbeing more likely to be put into swap.\n1, the default, will not set swappiness and use the system defaults."]
    #[serde(
        rename = "MemorySwappiness",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub memory_swappiness: ::std::option::Option<i64>,
    #[doc = "NanoCpus indicates number of CPUs allocated to the container.\nIt is an integer where one full CPU is indicated by 1000000000 (one\nbillion).\nThus, 2.5 CPUs (fractional portions of CPUs are allowed) would be\n2500000000 (2.5 billion).\nIn 'docker inspect' this is set exclusively of two further options in\nthe output (CpuPeriod and CpuQuota) which are both used to implement\nthis functionality.\nWe can't distinguish here, so if CpuQuota is set to the default of\n100000, we will set both CpuQuota, CpuPeriod, and NanoCpus. If\nCpuQuota is not the default, we will not set NanoCpus."]
    #[serde(
        rename = "NanoCpus",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub nano_cpus: ::std::option::Option<i64>,
    #[doc = "NetworkMode is the configuration of the container's network\nnamespace.\nPopulated as follows:\ndefault - A network namespace is being created and configured via CNI\nnone - A network namespace is being created, not configured via CNI\nhost - No network namespace created\ncontainer:<id> - Using another container's network namespace\nns:<path> - A path to a network namespace has been specified"]
    #[serde(
        rename = "NetworkMode",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub network_mode: ::std::option::Option<::std::string::String>,
    #[doc = "OomKillDisable indicates whether the kernel OOM killer is disabled\nfor the container."]
    #[serde(
        rename = "OomKillDisable",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub oom_kill_disable: ::std::option::Option<bool>,
    #[doc = "OOMScoreAdj is an adjustment that will be made to the container's OOM\nscore."]
    #[serde(
        rename = "OomScoreAdj",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub oom_score_adj: ::std::option::Option<i64>,
    #[doc = "PidMode represents the configuration of the container's PID\nnamespace.\nPopulated as follows:\n\"\" (empty string) - Default, a PID namespace will be created\nhost - No PID namespace created\ncontainer:<id> - Using another container's PID namespace\nns:<path> - A path to a PID namespace has been specified"]
    #[serde(
        rename = "PidMode",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub pid_mode: ::std::option::Option<::std::string::String>,
    #[doc = "PidsLimit is the maximum number of PIDs that may be created within\nthe container. 0, the default, indicates no limit."]
    #[serde(
        rename = "PidsLimit",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub pids_limit: ::std::option::Option<i64>,
    #[doc = "PortBindings contains the container's port bindings.\nIt is formatted as map[string][]InspectHostPort.\nThe string key here is formatted as <integer port number>/<protocol>\nand represents the container port. A single container port may be\nbound to multiple host ports (on different IPs)."]
    #[serde(
        rename = "PortBindings",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub port_bindings:
        ::std::collections::HashMap<::std::string::String, ::std::vec::Vec<InspectHostPort>>,
    #[doc = "Privileged indicates whether the container is running with elevated\nprivileges.\nThis has a very specific meaning in the Docker sense, so it's very\ndifficult to decode from the spec and config, and so is stored as an\nannotation."]
    #[serde(
        rename = "Privileged",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub privileged: ::std::option::Option<bool>,
    #[doc = "PublishAllPorts indicates whether image ports are being published.\nThis is not directly stored in libpod and is saved as an annotation."]
    #[serde(
        rename = "PublishAllPorts",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub publish_all_ports: ::std::option::Option<bool>,
    #[doc = "ReadonlyRootfs is whether the container will be mounted read-only."]
    #[serde(
        rename = "ReadonlyRootfs",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub readonly_rootfs: ::std::option::Option<bool>,
    #[serde(
        rename = "RestartPolicy",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub restart_policy: ::std::option::Option<InspectRestartPolicy>,
    #[doc = "Runtime is provided purely for Docker compatibility.\nIt is set unconditionally to \"oci\" as Podman does not presently\nsupport non-OCI runtimes."]
    #[serde(
        rename = "Runtime",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub runtime: ::std::option::Option<::std::string::String>,
    #[doc = "SecurityOpt is a list of security-related options that are set in the\ncontainer."]
    #[serde(
        rename = "SecurityOpt",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub security_opt: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "ShmSize",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub shm_size: ::std::option::Option<i64>,
    #[doc = "Tmpfs is a list of tmpfs filesystems that will be mounted into the\ncontainer.\nIt is a map of destination path to options for the mount."]
    #[serde(
        rename = "Tmpfs",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub tmpfs: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "Ulimits is a set of ulimits that will be set within the container."]
    #[serde(
        rename = "Ulimits",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub ulimits: ::std::vec::Vec<InspectUlimit>,
    #[doc = "UsernsMode represents the configuration of the container's user\nnamespace.\nWhen running rootless, a user namespace is created outside of libpod\nto allow some privileged operations. This will not be reflected here.\nPopulated as follows:\n\"\" (empty string) - No user namespace will be created\nprivate - The container will be run in a user namespace\ncontainer:<id> - Using another container's user namespace\nns:<path> - A path to a user namespace has been specified\nTODO Rootless has an additional 'keep-id' option, presently not\nreflected here."]
    #[serde(
        rename = "UsernsMode",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub userns_mode: ::std::option::Option<::std::string::String>,
    #[doc = "UTSMode represents the configuration of the container's UID\nnamespace.\nPopulated as follows:\n\"\" (empty string) - Default, a UTS namespace will be created\nhost - no UTS namespace created\ncontainer:<id> - Using another container's UTS namespace\nns:<path> - A path to a UTS namespace has been specified"]
    #[serde(
        rename = "UTSMode",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub uts_mode: ::std::option::Option<::std::string::String>,
    #[doc = "VolumeDriver is presently unused and is retained for Docker\ncompatibility."]
    #[serde(
        rename = "VolumeDriver",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub volume_driver: ::std::option::Option<::std::string::String>,
    #[doc = "VolumesFrom is a list of containers which this container uses volumes\nfrom. This is not handled directly within libpod and is stored in an\nannotation.\nIt is formatted as an array of container names and IDs."]
    #[serde(
        rename = "VolumesFrom",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub volumes_from: ::std::vec::Vec<::std::string::String>,
}
#[doc = "InspectContainerState provides a detailed record of a container's current\nstate. It is returned as part of InspectContainerData.\nAs with InspectContainerData, many portions of this struct are matched to\nDocker, but here we see more fields that are unused (nonsensical in the\ncontext of Libpod)."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct InspectContainerState {
    #[serde(
        rename = "CgroupPath",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cgroup_path: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "CheckpointLog",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub checkpoint_log: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "CheckpointPath",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub checkpoint_path: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Checkpointed",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub checkpointed: ::std::option::Option<bool>,
    #[serde(
        rename = "CheckpointedAt",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub checkpointed_at: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "ConmonPid",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub conmon_pid: ::std::option::Option<i64>,
    #[serde(
        rename = "Dead",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub dead: ::std::option::Option<bool>,
    #[serde(
        rename = "Error",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub error: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "ExitCode",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub exit_code: ::std::option::Option<i32>,
    #[serde(
        rename = "FinishedAt",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub finished_at: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Health",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub health: ::std::option::Option<HealthCheckResults>,
    #[serde(
        rename = "OciVersion",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub oci_version: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "OOMKilled",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub oom_killed: ::std::option::Option<bool>,
    #[serde(
        rename = "Paused",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub paused: ::std::option::Option<bool>,
    #[serde(rename = "Pid", skip_serializing_if = "::std::option::Option::is_none")]
    pub pid: ::std::option::Option<i64>,
    #[serde(
        rename = "Restarting",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub restarting: ::std::option::Option<bool>,
    #[serde(
        rename = "RestoreLog",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub restore_log: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Restored",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub restored: ::std::option::Option<bool>,
    #[serde(
        rename = "RestoredAt",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub restored_at: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Running",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub running: ::std::option::Option<bool>,
    #[serde(
        rename = "StartedAt",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub started_at: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Status",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub status: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "StoppedByUser",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub stopped_by_user: ::std::option::Option<bool>,
}
#[doc = "`InspectDevice`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct InspectDevice {
    #[doc = "CgroupPermissions is the permissions of the mounted device.\nPresently not populated.\nTODO."]
    #[serde(
        rename = "CgroupPermissions",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cgroup_permissions: ::std::option::Option<::std::string::String>,
    #[doc = "PathInContainer is the path of the device within the container."]
    #[serde(
        rename = "PathInContainer",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub path_in_container: ::std::option::Option<::std::string::String>,
    #[doc = "PathOnHost is the path of the device on the host."]
    #[serde(
        rename = "PathOnHost",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub path_on_host: ::std::option::Option<::std::string::String>,
}
#[doc = "InspectExecProcess contains information about the process in a given exec\nsession."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct InspectExecProcess {
    #[doc = "Arguments are the arguments to the entrypoint command of the exec\nsession."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub arguments: ::std::vec::Vec<::std::string::String>,
    #[doc = "Entrypoint is the entrypoint for the exec session (the command that\nwill be executed in the container)."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub entrypoint: ::std::option::Option<::std::string::String>,
    #[doc = "Privileged is whether the exec session will be started with elevated\nprivileges."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub privileged: ::std::option::Option<bool>,
    #[doc = "Tty is whether the exec session created a terminal."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tty: ::std::option::Option<bool>,
    #[doc = "User is the user the exec session was started as."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub user: ::std::option::Option<::std::string::String>,
}
#[doc = "`InspectExecSession`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct InspectExecSession {
    #[doc = "CanRemove is legacy and used purely for compatibility reasons.\nWill always be set to true, unless the exec session is running."]
    #[serde(
        rename = "CanRemove",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub can_remove: ::std::option::Option<bool>,
    #[doc = "ContainerID is the ID of the container this exec session is attached\nto."]
    #[serde(
        rename = "ContainerID",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub container_id: ::std::option::Option<::std::string::String>,
    #[doc = "DetachKeys are the detach keys used by the exec session.\nIf set to \"\" the default keys are being used.\nWill show \"<none>\" if no detach keys are set."]
    #[serde(
        rename = "DetachKeys",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub detach_keys: ::std::option::Option<::std::string::String>,
    #[doc = "ExitCode is the exit code of the exec session. Will be set to 0 if\nthe exec session has not yet exited."]
    #[serde(
        rename = "ExitCode",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub exit_code: ::std::option::Option<i64>,
    #[doc = "ID is the ID of the exec session."]
    #[serde(rename = "ID", skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[doc = "OpenStderr is whether the container's STDERR stream will be attached.\nAlways set to true if the exec session created a TTY."]
    #[serde(
        rename = "OpenStderr",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub open_stderr: ::std::option::Option<bool>,
    #[doc = "OpenStdin is whether the container's STDIN stream will be attached\nto."]
    #[serde(
        rename = "OpenStdin",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub open_stdin: ::std::option::Option<bool>,
    #[doc = "OpenStdout is whether the container's STDOUT stream will be attached.\nAlways set to true if the exec session created a TTY."]
    #[serde(
        rename = "OpenStdout",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub open_stdout: ::std::option::Option<bool>,
    #[doc = "Pid is the PID of the exec session's process.\nWill be set to 0 if the exec session is not running."]
    #[serde(rename = "Pid", skip_serializing_if = "::std::option::Option::is_none")]
    pub pid: ::std::option::Option<i64>,
    #[serde(
        rename = "ProcessConfig",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub process_config: ::std::option::Option<InspectExecProcess>,
    #[doc = "Running is whether the exec session is running."]
    #[serde(
        rename = "Running",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub running: ::std::option::Option<bool>,
}
#[doc = "InspectHostPort provides information on a port on the host that a container's\nport is bound to."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct InspectHostPort {
    #[doc = "IP on the host we are bound to. \"\" if not specified (binding to all\nIPs)."]
    #[serde(
        rename = "HostIp",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub host_ip: ::std::option::Option<::std::string::String>,
    #[doc = "Port on the host we are bound to. No special formatting - just an\ninteger stuffed into a string."]
    #[serde(
        rename = "HostPort",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub host_port: ::std::option::Option<::std::string::String>,
}
#[doc = "`InspectIdMappings`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct InspectIdMappings {
    #[serde(
        rename = "GidMap",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub gid_map: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "UidMap",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub uid_map: ::std::vec::Vec<::std::string::String>,
}
#[doc = "InspectLogConfig holds information about a container's configured log driver"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct InspectLogConfig {
    #[serde(
        rename = "Config",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub config: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "Path specifies a path to the log file"]
    #[serde(
        rename = "Path",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub path: ::std::option::Option<::std::string::String>,
    #[doc = "Size specifies a maximum size of the container log"]
    #[serde(
        rename = "Size",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub size: ::std::option::Option<::std::string::String>,
    #[doc = "Tag specifies a custom log tag for the container"]
    #[serde(rename = "Tag", skip_serializing_if = "::std::option::Option::is_none")]
    pub tag: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Type",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub type_: ::std::option::Option<::std::string::String>,
}
#[doc = "InspectMount provides a record of a single mount in a container. It contains\nfields for both named and normal volumes. Only user-specified volumes will be\nincluded, and tmpfs volumes are not included even if the user specified them."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct InspectMount {
    #[doc = "The destination directory for the volume. Specified as a path within\nthe container, as it would be passed into the OCI runtime."]
    #[serde(
        rename = "Destination",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub destination: ::std::option::Option<::std::string::String>,
    #[doc = "The driver used for the named volume. Empty for bind mounts."]
    #[serde(
        rename = "Driver",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub driver: ::std::option::Option<::std::string::String>,
    #[doc = "Contains SELinux :z/:Z mount options. Unclear what, if anything, else\ngoes in here."]
    #[serde(
        rename = "Mode",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub mode: ::std::option::Option<::std::string::String>,
    #[doc = "The name of the volume. Empty for bind mounts."]
    #[serde(
        rename = "Name",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
    #[doc = "All remaining mount options. Additional data, not present in the\noriginal output."]
    #[serde(
        rename = "Options",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub options: ::std::vec::Vec<::std::string::String>,
    #[doc = "Mount propagation for the mount. Can be empty if not specified, but\nis always printed - no omitempty."]
    #[serde(
        rename = "Propagation",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub propagation: ::std::option::Option<::std::string::String>,
    #[doc = "Whether the volume is read-write"]
    #[serde(rename = "RW", skip_serializing_if = "::std::option::Option::is_none")]
    pub rw: ::std::option::Option<bool>,
    #[doc = "The source directory for the volume."]
    #[serde(
        rename = "Source",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub source: ::std::option::Option<::std::string::String>,
    #[doc = "SubPath object from the volume. Specified as a path within\nthe source volume to be mounted at the Destination."]
    #[serde(
        rename = "SubPath",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub sub_path: ::std::option::Option<::std::string::String>,
    #[doc = "Whether the mount is a volume or bind mount. Allowed values are\n\"volume\" and \"bind\"."]
    #[serde(
        rename = "Type",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub type_: ::std::option::Option<::std::string::String>,
}
#[doc = "InspectNetworkSettings holds information about the network settings of the\ncontainer.\nMany fields are maintained only for compatibility with `docker inspect` and\nare unused within Libpod."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct InspectNetworkSettings {
    #[doc = "AdditionalMacAddresses is a set of additional MAC Addresses beyond\nthe first. CNI may configure more than one interface for a single\nnetwork, which can cause this."]
    #[serde(
        rename = "AdditionalMACAddresses",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub additional_mac_addresses: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "Bridge",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub bridge: ::std::option::Option<::std::string::String>,
    #[doc = "EndpointID is unused, maintained exclusively for compatibility."]
    #[serde(
        rename = "EndpointID",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub endpoint_id: ::std::option::Option<::std::string::String>,
    #[doc = "Gateway is the IP address of the gateway this network will use."]
    #[serde(
        rename = "Gateway",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub gateway: ::std::option::Option<::std::string::String>,
    #[doc = "GlobalIPv6Address is the global-scope IPv6 Address for this network."]
    #[serde(
        rename = "GlobalIPv6Address",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub global_i_pv6_address: ::std::option::Option<::std::string::String>,
    #[doc = "GlobalIPv6PrefixLen is the length of the subnet mask of this network."]
    #[serde(
        rename = "GlobalIPv6PrefixLen",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub global_i_pv6_prefix_len: ::std::option::Option<i64>,
    #[serde(
        rename = "HairpinMode",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub hairpin_mode: ::std::option::Option<bool>,
    #[doc = "IPv6Gateway is the IPv6 gateway this network will use."]
    #[serde(
        rename = "IPv6Gateway",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub i_pv6_gateway: ::std::option::Option<::std::string::String>,
    #[doc = "IPAddress is the IP address for this network."]
    #[serde(
        rename = "IPAddress",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub ip_address: ::std::option::Option<::std::string::String>,
    #[doc = "IPPrefixLen is the length of the subnet mask of this network."]
    #[serde(
        rename = "IPPrefixLen",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub ip_prefix_len: ::std::option::Option<i64>,
    #[serde(
        rename = "LinkLocalIPv6Address",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub link_local_i_pv6_address: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "LinkLocalIPv6PrefixLen",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub link_local_i_pv6_prefix_len: ::std::option::Option<i64>,
    #[doc = "MacAddress is the MAC address for the interface in this network."]
    #[serde(
        rename = "MacAddress",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub mac_address: ::std::option::Option<::std::string::String>,
    #[doc = "Networks contains information on non-default networks this\ncontainer has joined.\nIt is a map of network name to network information."]
    #[serde(
        rename = "Networks",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub networks: ::std::collections::HashMap<::std::string::String, InspectAdditionalNetwork>,
    #[serde(
        rename = "Ports",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub ports: ::std::collections::HashMap<::std::string::String, ::std::vec::Vec<InspectHostPort>>,
    #[serde(
        rename = "SandboxID",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub sandbox_id: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "SandboxKey",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub sandbox_key: ::std::option::Option<::std::string::String>,
    #[doc = "SecondaryIPv6Addresses is a list of extra IPv6 Addresses that the\ncontainer has been assigned in this network."]
    #[serde(
        rename = "SecondaryIPv6Addresses",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub secondary_i_pv6_addresses: ::std::vec::Vec<Address>,
    #[doc = "SecondaryIPAddresses is a list of extra IP Addresses that the\ncontainer has been assigned in this network."]
    #[serde(
        rename = "SecondaryIPAddresses",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub secondary_ip_addresses: ::std::vec::Vec<Address>,
}
#[doc = "`InspectPodContainerInfo`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct InspectPodContainerInfo {
    #[doc = "ID is the ID of the container."]
    #[serde(rename = "Id", skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[doc = "Name is the name of the container."]
    #[serde(
        rename = "Name",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
    #[doc = "State is the current status of the container."]
    #[serde(
        rename = "State",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub state: ::std::option::Option<::std::string::String>,
}
#[doc = "InspectPodData contains detailed information on a pod's configuration and\nstate. It is used as the output of Inspect on pods."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct InspectPodData {
    #[doc = "BlkioWeight contains the blkio weight limit for the pod"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub blkio_weight: ::std::option::Option<i64>,
    #[doc = "BlkioWeightDevice contains the blkio weight device limits for the pod"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub blkio_weight_device: ::std::vec::Vec<InspectBlkioWeightDevice>,
    #[doc = "CgroupParent is the parent of the pod's Cgroup."]
    #[serde(
        rename = "CgroupParent",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cgroup_parent: ::std::option::Option<::std::string::String>,
    #[doc = "CgroupPath is the path to the pod's Cgroup."]
    #[serde(
        rename = "CgroupPath",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cgroup_path: ::std::option::Option<::std::string::String>,
    #[doc = "Containers gives a brief summary of all containers in the pod and\ntheir current status."]
    #[serde(
        rename = "Containers",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub containers: ::std::vec::Vec<InspectPodContainerInfo>,
    #[doc = "CPUPeriod contains the CPU period of the pod"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cpu_period: ::std::option::Option<i64>,
    #[doc = "CPUQuota contains the CPU quota of the pod"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cpu_quota: ::std::option::Option<i64>,
    #[doc = "CPUShares contains the cpu shares for the pod"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cpu_shares: ::std::option::Option<i64>,
    #[doc = "CPUSetCPUs contains linux specific CPU data for the pod"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cpuset_cpus: ::std::option::Option<::std::string::String>,
    #[doc = "CPUSetMems contains linux specific CPU data for the pod"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cpuset_mems: ::std::option::Option<::std::string::String>,
    #[doc = "CreateCgroup is whether this pod will create its own Cgroup to group\ncontainers under."]
    #[serde(
        rename = "CreateCgroup",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub create_cgroup: ::std::option::Option<bool>,
    #[doc = "CreateCommand is the full command plus arguments of the process the\ncontainer has been created with."]
    #[serde(
        rename = "CreateCommand",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub create_command: ::std::vec::Vec<::std::string::String>,
    #[doc = "CreateInfra is whether this pod will create an infra container to\nshare namespaces."]
    #[serde(
        rename = "CreateInfra",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub create_infra: ::std::option::Option<bool>,
    #[doc = "Created is the time when the pod was created."]
    #[serde(
        rename = "Created",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub created: ::std::option::Option<::std::string::String>,
    #[doc = "BlkioDeviceReadBps contains the Read/Access limit for the pod's devices"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub device_read_bps: ::std::vec::Vec<InspectBlkioThrottleDevice>,
    #[doc = "BlkioDeviceReadBps contains the Read/Access limit for the pod's devices"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub device_write_bps: ::std::vec::Vec<InspectBlkioThrottleDevice>,
    #[doc = "Devices contains the specified host devices"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub devices: ::std::vec::Vec<InspectDevice>,
    #[doc = "ExitPolicy of the pod."]
    #[serde(
        rename = "ExitPolicy",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub exit_policy: ::std::option::Option<::std::string::String>,
    #[doc = "Hostname is the hostname that the pod will set."]
    #[serde(
        rename = "Hostname",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub hostname: ::std::option::Option<::std::string::String>,
    #[doc = "ID is the ID of the pod."]
    #[serde(rename = "Id", skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "InfraConfig",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub infra_config: ::std::option::Option<InspectPodInfraConfig>,
    #[doc = "InfraContainerID is the ID of the pod's infra container, if one is\npresent."]
    #[serde(
        rename = "InfraContainerID",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub infra_container_id: ::std::option::Option<::std::string::String>,
    #[doc = "Labels is a set of key-value labels that have been applied to the\npod."]
    #[serde(
        rename = "Labels",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub labels: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "Number of the pod's Libpod lock."]
    #[serde(
        rename = "LockNumber",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub lock_number: ::std::option::Option<i64>,
    #[doc = "MemoryLimit contains the specified cgroup memory limit for the pod"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub memory_limit: ::std::option::Option<i64>,
    #[doc = "MemorySwap contains the specified memory swap limit for the pod"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub memory_swap: ::std::option::Option<i64>,
    #[doc = "Mounts contains volume related information for the pod"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub mounts: ::std::vec::Vec<InspectMount>,
    #[doc = "Name is the name of the pod."]
    #[serde(
        rename = "Name",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
    #[doc = "Namespace is the Libpod namespace the pod is placed in."]
    #[serde(
        rename = "Namespace",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub namespace: ::std::option::Option<::std::string::String>,
    #[doc = "NumContainers is the number of containers in the pod, including the\ninfra container."]
    #[serde(
        rename = "NumContainers",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub num_containers: ::std::option::Option<i64>,
    #[doc = "RestartPolicy of the pod."]
    #[serde(
        rename = "RestartPolicy",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub restart_policy: ::std::option::Option<::std::string::String>,
    #[doc = "SecurityOpt contains the specified security labels and related SELinux information"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub security_opt: ::std::vec::Vec<::std::string::String>,
    #[doc = "SharedNamespaces contains a list of namespaces that will be shared by\ncontainers within the pod. Can only be set if CreateInfra is true."]
    #[serde(
        rename = "SharedNamespaces",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub shared_namespaces: ::std::vec::Vec<::std::string::String>,
    #[doc = "State represents the current state of the pod."]
    #[serde(
        rename = "State",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub state: ::std::option::Option<::std::string::String>,
    #[doc = "VolumesFrom contains the containers that the pod inherits mounts from"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub volumes_from: ::std::vec::Vec<::std::string::String>,
}
#[doc = "InspectPodInfraConfig contains the configuration of the pod's infra\ncontainer."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct InspectPodInfraConfig {
    #[doc = "CPUPeriod contains the CPU period of the pod"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cpu_period: ::std::option::Option<i64>,
    #[doc = "CPUQuota contains the CPU quota of the pod"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cpu_quota: ::std::option::Option<i64>,
    #[doc = "CPUSetCPUs contains linux specific CPU data for the container"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cpuset_cpus: ::std::option::Option<::std::string::String>,
    #[doc = "DNSOption is a set of DNS options that will be used by the infra\ncontainer's resolv.conf and shared with the remainder of the pod."]
    #[serde(
        rename = "DNSOption",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub dns_option: ::std::vec::Vec<::std::string::String>,
    #[doc = "DNSSearch is a set of DNS search domains that will be used by the\ninfra container's resolv.conf and shared with the remainder of the\npod."]
    #[serde(
        rename = "DNSSearch",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub dns_search: ::std::vec::Vec<::std::string::String>,
    #[doc = "DNSServer is a set of DNS Servers that will be used by the infra\ncontainer's resolv.conf and shared with the remainder of the pod."]
    #[serde(
        rename = "DNSServer",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub dns_server: ::std::vec::Vec<::std::string::String>,
    #[doc = "HostAdd adds a number of hosts to the infra container's resolv.conf\nwhich will be shared with the rest of the pod."]
    #[serde(
        rename = "HostAdd",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub host_add: ::std::vec::Vec<::std::string::String>,
    #[doc = "HostNetwork is whether the infra container (and thus the whole pod)\nwill use the host's network and not create a network namespace."]
    #[serde(
        rename = "HostNetwork",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub host_network: ::std::option::Option<bool>,
    #[doc = "HostsFile is the base file to create the `/etc/hosts` file inside the infra container\nwhich will be shared with the rest of the pod."]
    #[serde(
        rename = "HostsFile",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub hosts_file: ::std::option::Option<::std::string::String>,
    #[doc = "NetworkOptions are additional options for each network"]
    #[serde(
        rename = "NetworkOptions",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub network_options:
        ::std::collections::HashMap<::std::string::String, ::std::vec::Vec<::std::string::String>>,
    #[doc = "Networks is a list of networks the pod will join."]
    #[serde(
        rename = "Networks",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub networks: ::std::vec::Vec<::std::string::String>,
    #[doc = "NoManageHostname indicates that the pod will not manage /etc/hostname\nand instead each container will handle their own."]
    #[serde(
        rename = "NoManageHostname",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub no_manage_hostname: ::std::option::Option<bool>,
    #[doc = "NoManageHosts indicates that the pod will not manage /etc/hosts and\ninstead each container will handle their own."]
    #[serde(
        rename = "NoManageHosts",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub no_manage_hosts: ::std::option::Option<bool>,
    #[doc = "NoManageResolvConf indicates that the pod will not manage resolv.conf\nand instead each container will handle their own."]
    #[serde(
        rename = "NoManageResolvConf",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub no_manage_resolv_conf: ::std::option::Option<bool>,
    #[doc = "Pid is the PID namespace mode of the pod's infra container"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub pid_ns: ::std::option::Option<::std::string::String>,
    #[doc = "PortBindings are ports that will be forwarded to the infra container\nand then shared with the pod."]
    #[serde(
        rename = "PortBindings",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub port_bindings:
        ::std::collections::HashMap<::std::string::String, ::std::vec::Vec<InspectHostPort>>,
    #[doc = "StaticIP is a static IPv4 that will be assigned to the infra\ncontainer and then used by the pod."]
    #[serde(
        rename = "StaticIP",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub static_ip: ::std::option::Option<::std::string::String>,
    #[doc = "StaticMAC is a static MAC address that will be assigned to the infra\ncontainer and then used by the pod."]
    #[serde(
        rename = "StaticMAC",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub static_mac: ::std::option::Option<::std::string::String>,
    #[doc = "UserNS is the usernamespace that all the containers in the pod will join."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub userns: ::std::option::Option<::std::string::String>,
    #[doc = "UtsNS is the uts namespace that all containers in the pod will join"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub uts_ns: ::std::option::Option<::std::string::String>,
}
#[doc = "`InspectRestartPolicy`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct InspectRestartPolicy {
    #[doc = "MaximumRetryCount is the maximum number of retries allowed if the\n\"on-failure\" restart policy is in use. Not used if \"on-failure\" is\nnot set."]
    #[serde(
        rename = "MaximumRetryCount",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub maximum_retry_count: ::std::option::Option<i64>,
    #[doc = "Name contains the container's restart policy.\nAllowable values are \"no\" or \"\" (take no action),\n\"on-failure\" (restart on non-zero exit code, with an optional max\nretry count), and \"always\" (always restart on container stop, unless\nexplicitly requested by API).\nNote that this is NOT actually a name of any sort - the poor naming\nis for Docker compatibility."]
    #[serde(
        rename = "Name",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
}
#[doc = "InspectSecret contains information on secrets mounted inside the container"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct InspectSecret {
    #[doc = "ID is the GID of the mounted secret file"]
    #[serde(rename = "GID", skip_serializing_if = "::std::option::Option::is_none")]
    pub gid: ::std::option::Option<i64>,
    #[doc = "ID is the ID of the secret"]
    #[serde(rename = "ID", skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[doc = "ID is the ID of the mode of the mounted secret file"]
    #[serde(
        rename = "Mode",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub mode: ::std::option::Option<i64>,
    #[doc = "Name is the name of the secret"]
    #[serde(
        rename = "Name",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
    #[doc = "ID is the UID of the mounted secret file"]
    #[serde(rename = "UID", skip_serializing_if = "::std::option::Option::is_none")]
    pub uid: ::std::option::Option<i64>,
}
#[doc = "`InspectUlimit`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct InspectUlimit {
    #[doc = "Hard is the hard limit that will be applied."]
    #[serde(
        rename = "Hard",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub hard: ::std::option::Option<i64>,
    #[doc = "Name is the name (type) of the ulimit."]
    #[serde(
        rename = "Name",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
    #[doc = "Soft is the soft limit that will be applied."]
    #[serde(
        rename = "Soft",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub soft: ::std::option::Option<i64>,
}
#[doc = "See type [IPNet] and func [ParseCIDR] for details."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct IpMask(pub ::std::vec::Vec<i64>);
impl ::std::ops::Deref for IpMask {
    type Target = ::std::vec::Vec<i64>;
    fn deref(&self) -> &::std::vec::Vec<i64> {
        &self.0
    }
}
impl ::std::convert::From<IpMask> for ::std::vec::Vec<i64> {
    fn from(value: IpMask) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::vec::Vec<i64>> for IpMask {
    fn from(value: ::std::vec::Vec<i64>) -> Self {
        Self(value)
    }
}
#[doc = "`IpNet`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct IpNet {
    #[serde(rename = "IP", skip_serializing_if = "::std::option::Option::is_none")]
    pub ip: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Mask",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub mask: ::std::option::Option<IpMask>,
}
#[doc = "IPAM represents IP Address Management"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct Ipam {
    #[serde(
        rename = "Config",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub config: ::std::vec::Vec<IpamConfig>,
    #[serde(
        rename = "Driver",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub driver: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Options",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub options: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
}
#[doc = "IPAMConfig represents IPAM configurations"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct IpamConfig {
    #[serde(
        rename = "AuxiliaryAddresses",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub auxiliary_addresses:
        ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(
        rename = "Gateway",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub gateway: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "IPRange",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub ip_range: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Subnet",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub subnet: ::std::option::Option<::std::string::String>,
}
#[doc = "`IpcMode`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
#[serde(transparent)]
pub struct IpcMode(pub ::std::string::String);
impl ::std::ops::Deref for IpcMode {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<IpcMode> for ::std::string::String {
    fn from(value: IpcMode) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for IpcMode {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::std::fmt::Display for IpcMode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
impl ::std::str::FromStr for IpcMode {
    type Err = ::std::convert::Infallible;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.to_string()))
    }
}
#[doc = "Isolation represents the isolation technology of a container. The supported\nvalues are platform specific"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
#[serde(transparent)]
pub struct Isolation(pub ::std::string::String);
impl ::std::ops::Deref for Isolation {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Isolation> for ::std::string::String {
    fn from(value: Isolation) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Isolation {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::std::fmt::Display for Isolation {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
impl ::std::str::FromStr for Isolation {
    type Err = ::std::convert::Infallible;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.to_string()))
    }
}
#[doc = "`LeaseRange`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct LeaseRange {
    #[doc = "EndIP last IP in the subnet which should be used to assign ips."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub end_ip: ::std::option::Option<::std::string::String>,
    #[doc = "StartIP first IP in the subnet which should be used to assign ips."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub start_ip: ::std::option::Option<::std::string::String>,
}
#[doc = "`LibpodContainersRmReport`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct LibpodContainersRmReport {
    #[doc = "Error which occurred during Rm operation (if any).\nThis field is optional and may be omitted if no error occurred."]
    #[serde(rename = "Err", skip_serializing_if = "::std::option::Option::is_none")]
    pub err: ::std::option::Option<::std::string::String>,
    #[serde(rename = "Id", skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
}
#[doc = "`LibpodImageSummary`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct LibpodImageSummary {
    #[doc = "Podman extensions"]
    #[serde(
        rename = "Arch",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub arch: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Containers",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub containers: ::std::option::Option<i64>,
    #[serde(
        rename = "Created",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub created: ::std::option::Option<i64>,
    #[serde(
        rename = "Dangling",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub dangling: ::std::option::Option<bool>,
    #[serde(
        rename = "Digest",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub digest: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "History",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub history: ::std::vec::Vec<::std::string::String>,
    #[serde(rename = "Id", skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[doc = "IsManifestList is a ptr so we can distinguish between a true\njson empty response and false.  the docker compat side needs to return\nempty; where as the libpod side needs a value of true or false"]
    #[serde(
        rename = "IsManifestList",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_manifest_list: ::std::option::Option<bool>,
    #[serde(
        rename = "Labels",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub labels: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(
        rename = "Names",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub names: ::std::vec::Vec<::std::string::String>,
    #[serde(rename = "Os", skip_serializing_if = "::std::option::Option::is_none")]
    pub os: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "ParentId",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub parent_id: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "ReadOnly",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub read_only: ::std::option::Option<bool>,
    #[serde(
        rename = "RepoDigests",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub repo_digests: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "RepoTags",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub repo_tags: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "SharedSize",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub shared_size: ::std::option::Option<i64>,
    #[serde(
        rename = "Size",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub size: ::std::option::Option<i64>,
    #[serde(
        rename = "VirtualSize",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub virtual_size: ::std::option::Option<i64>,
}
#[doc = "`LibpodImagesPullReport`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct LibpodImagesPullReport {
    #[doc = "Error contains text of errors from c/image"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    #[doc = "ID contains image id (retained for backwards compatibility)"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[doc = "Images contains the ID's of the images pulled"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub images: ::std::vec::Vec<::std::string::String>,
    #[doc = "Stream used to provide output from c/image"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub stream: ::std::option::Option<::std::string::String>,
}
#[doc = "LibpodImagesRemoveReport is the return type for image removal via the rest\napi."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct LibpodImagesRemoveReport {
    #[doc = "Deleted images."]
    #[serde(
        rename = "Deleted",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub deleted: ::std::vec::Vec<::std::string::String>,
    #[doc = "Image removal requires is to return data and an error."]
    #[serde(
        rename = "Errors",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub errors: ::std::vec::Vec<::std::string::String>,
    #[doc = "ExitCode describes the exit codes as described in the `podman rmi`\nman page."]
    #[serde(
        rename = "ExitCode",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub exit_code: ::std::option::Option<i64>,
    #[doc = "Untagged images. Can be longer than Deleted."]
    #[serde(
        rename = "Untagged",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub untagged: ::std::vec::Vec<::std::string::String>,
}
#[doc = "Info is the overall struct that describes the host system\nrunning libpod/podman"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct LibpodInfo {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub host: ::std::option::Option<HostInfo>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub plugins: ::std::option::Option<Plugins>,
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::serde_json::Map::is_empty"
    )]
    pub registries: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub store: ::std::option::Option<StoreInfo>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub version: ::std::option::Option<Version>,
}
#[doc = "LinuxBlockIO for Linux cgroup 'blkio' resource management"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct LinuxBlockIo {
    #[doc = "Specifies tasks' weight in the given cgroup while competing with the cgroup's child cgroups, CFQ scheduler only"]
    #[serde(
        rename = "leafWeight",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub leaf_weight: ::std::option::Option<i64>,
    #[doc = "IO read rate limit per cgroup per device, bytes per second"]
    #[serde(
        rename = "throttleReadBpsDevice",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub throttle_read_bps_device: ::std::vec::Vec<LinuxThrottleDevice>,
    #[doc = "IO read rate limit per cgroup per device, IO per second"]
    #[serde(
        rename = "throttleReadIOPSDevice",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub throttle_read_iops_device: ::std::vec::Vec<LinuxThrottleDevice>,
    #[doc = "IO write rate limit per cgroup per device, bytes per second"]
    #[serde(
        rename = "throttleWriteBpsDevice",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub throttle_write_bps_device: ::std::vec::Vec<LinuxThrottleDevice>,
    #[doc = "IO write rate limit per cgroup per device, IO per second"]
    #[serde(
        rename = "throttleWriteIOPSDevice",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub throttle_write_iops_device: ::std::vec::Vec<LinuxThrottleDevice>,
    #[doc = "Specifies per cgroup weight"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub weight: ::std::option::Option<i64>,
    #[doc = "Weight per cgroup per device, can override BlkioWeight"]
    #[serde(
        rename = "weightDevice",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub weight_device: ::std::vec::Vec<LinuxWeightDevice>,
}
#[doc = "LinuxBlockIODevice holds major:minor format supported in blkio cgroup"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct LinuxBlockIoDevice {
    #[doc = "Major is the device's major number."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub major: ::std::option::Option<i64>,
    #[doc = "Minor is the device's minor number."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub minor: ::std::option::Option<i64>,
}
#[doc = "LinuxCPU for Linux cgroup 'cpu' resource management"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct LinuxCpu {
    #[doc = "CPU hardcap burst limit (in usecs). Allowed accumulated cpu time additionally for burst in a\ngiven period."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub burst: ::std::option::Option<i64>,
    #[doc = "CPUs to use within the cpuset. Default is to use any CPU available."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cpus: ::std::option::Option<::std::string::String>,
    #[doc = "cgroups are configured with minimum weight, 0: default behavior, 1: SCHED_IDLE."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub idle: ::std::option::Option<i64>,
    #[doc = "List of memory nodes in the cpuset. Default is to use any available memory node."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub mems: ::std::option::Option<::std::string::String>,
    #[doc = "CPU period to be used for hardcapping (in usecs)."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub period: ::std::option::Option<i64>,
    #[doc = "CPU hardcap limit (in usecs). Allowed cpu time in a given period."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub quota: ::std::option::Option<i64>,
    #[doc = "CPU period to be used for realtime scheduling (in usecs)."]
    #[serde(
        rename = "realtimePeriod",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub realtime_period: ::std::option::Option<i64>,
    #[doc = "How much time realtime scheduling may use (in usecs)."]
    #[serde(
        rename = "realtimeRuntime",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub realtime_runtime: ::std::option::Option<i64>,
    #[doc = "CPU shares (relative weight (ratio) vs. other cgroups with cpu shares)."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shares: ::std::option::Option<i64>,
}
#[doc = "LinuxDevice represents the mknod information for a Linux special device file"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct LinuxDevice {
    #[serde(
        rename = "fileMode",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub file_mode: ::std::option::Option<FileMode>,
    #[doc = "Gid of the device."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub gid: ::std::option::Option<i64>,
    #[doc = "Major is the device's major number."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub major: ::std::option::Option<i64>,
    #[doc = "Minor is the device's minor number."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub minor: ::std::option::Option<i64>,
    #[doc = "Path to the device."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub path: ::std::option::Option<::std::string::String>,
    #[doc = "Device type, block, char, etc."]
    #[serde(
        rename = "type",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub type_: ::std::option::Option<::std::string::String>,
    #[doc = "UID of the device."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub uid: ::std::option::Option<i64>,
}
#[doc = "LinuxDeviceCgroup represents a device rule for the devices specified to\nthe device controller"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct LinuxDeviceCgroup {
    #[doc = "Cgroup access permissions format, rwm."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub access: ::std::option::Option<::std::string::String>,
    #[doc = "Allow or deny"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub allow: ::std::option::Option<bool>,
    #[doc = "Major is the device's major number."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub major: ::std::option::Option<i64>,
    #[doc = "Minor is the device's minor number."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub minor: ::std::option::Option<i64>,
    #[doc = "Device type, block, char, etc."]
    #[serde(
        rename = "type",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub type_: ::std::option::Option<::std::string::String>,
}
#[doc = "Default to reservation limits if supported. Otherwise fallback to page fault limits."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct LinuxHugepageLimit {
    #[doc = "Limit is the limit of \"hugepagesize\" hugetlb reservations (if supported) or usage."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub limit: ::std::option::Option<i64>,
    #[doc = "Pagesize is the hugepage size.\nFormat: \"<size><unit-prefix>B' (e.g. 64KB, 2MB, 1GB, etc.)."]
    #[serde(
        rename = "pageSize",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub page_size: ::std::option::Option<::std::string::String>,
}
#[doc = "LinuxIDMapping specifies UID/GID mappings"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct LinuxIdMapping {
    #[doc = "ContainerID is the starting UID/GID in the container"]
    #[serde(
        rename = "containerID",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub container_id: ::std::option::Option<i64>,
    #[doc = "HostID is the starting UID/GID on the host to be mapped to 'ContainerID'"]
    #[serde(
        rename = "hostID",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub host_id: ::std::option::Option<i64>,
    #[doc = "Size is the number of IDs to be mapped"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub size: ::std::option::Option<i64>,
}
#[doc = "LinuxIntelRdt has container runtime resource constraints for Intel RDT CAT and MBA\nfeatures and flags enabling Intel RDT CMT and MBM features.\nIntel RDT features are available in Linux 4.14 and newer kernel versions."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct LinuxIntelRdt {
    #[doc = "The identity for RDT Class of Service"]
    #[serde(
        rename = "closID",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub clos_id: ::std::option::Option<::std::string::String>,
    #[doc = "EnableCMT is the flag to indicate if the Intel RDT CMT is enabled. CMT (Cache Monitoring Technology) supports monitoring of\nthe last-level cache (LLC) occupancy for the container."]
    #[serde(
        rename = "enableCMT",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub enable_cmt: ::std::option::Option<bool>,
    #[doc = "EnableMBM is the flag to indicate if the Intel RDT MBM is enabled. MBM (Memory Bandwidth Monitoring) supports monitoring of\ntotal and local memory bandwidth for the container."]
    #[serde(
        rename = "enableMBM",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub enable_mbm: ::std::option::Option<bool>,
    #[doc = "The schema for L3 cache id and capacity bitmask (CBM)\nFormat: \"L3:<cache_id0>=<cbm0>;<cache_id1>=<cbm1>;...\""]
    #[serde(
        rename = "l3CacheSchema",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub l3_cache_schema: ::std::option::Option<::std::string::String>,
    #[doc = "The schema of memory bandwidth per L3 cache id\nFormat: \"MB:<cache_id0>=bandwidth0;<cache_id1>=bandwidth1;...\"\nThe unit of memory bandwidth is specified in \"percentages\" by\ndefault, and in \"MBps\" if MBA Software Controller is enabled."]
    #[serde(
        rename = "memBwSchema",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub mem_bw_schema: ::std::option::Option<::std::string::String>,
}
#[doc = "LinuxInterfacePriority for network interfaces"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct LinuxInterfacePriority {
    #[doc = "Name is the name of the network interface"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    #[doc = "Priority for the interface"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub priority: ::std::option::Option<i64>,
}
#[doc = "LinuxMemory for Linux cgroup 'memory' resource management"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct LinuxMemory {
    #[doc = "CheckBeforeUpdate enables checking if a new memory limit is lower\nthan the current usage during update, and if so, rejecting the new\nlimit."]
    #[serde(
        rename = "checkBeforeUpdate",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub check_before_update: ::std::option::Option<bool>,
    #[doc = "DisableOOMKiller disables the OOM killer for out of memory conditions"]
    #[serde(
        rename = "disableOOMKiller",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub disable_oom_killer: ::std::option::Option<bool>,
    #[doc = "Kernel memory limit (in bytes).\n\nDeprecated: kernel-memory limits are not supported in cgroups v2, and\nwere obsoleted in [kernel v5.4]. This field should no longer be used,\nas it may be ignored by runtimes.\n\n[kernel v5.4]: https://github.com/torvalds/linux/commit/0158115f702b0ba208ab0"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub kernel: ::std::option::Option<i64>,
    #[doc = "Kernel memory limit for tcp (in bytes)"]
    #[serde(
        rename = "kernelTCP",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub kernel_tcp: ::std::option::Option<i64>,
    #[doc = "Memory limit (in bytes)."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub limit: ::std::option::Option<i64>,
    #[doc = "Memory reservation or soft_limit (in bytes)."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reservation: ::std::option::Option<i64>,
    #[doc = "Total memory limit (memory + swap)."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub swap: ::std::option::Option<i64>,
    #[doc = "How aggressive the kernel will swap memory pages."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub swappiness: ::std::option::Option<i64>,
    #[doc = "Enables hierarchical memory accounting"]
    #[serde(
        rename = "useHierarchy",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub use_hierarchy: ::std::option::Option<bool>,
}
#[doc = "LinuxNetwork identification and priority configuration"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct LinuxNetwork {
    #[doc = "Set class identifier for container's network packets"]
    #[serde(
        rename = "classID",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub class_id: ::std::option::Option<i64>,
    #[doc = "Set priority of network traffic for container"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub priorities: ::std::vec::Vec<LinuxInterfacePriority>,
}
#[doc = "LinuxPersonality represents the Linux personality syscall input"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct LinuxPersonality {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub domain: ::std::option::Option<LinuxPersonalityDomain>,
    #[doc = "Additional flags"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub flags: ::std::vec::Vec<LinuxPersonalityFlag>,
}
#[doc = "`LinuxPersonalityDomain`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
#[serde(transparent)]
pub struct LinuxPersonalityDomain(pub ::std::string::String);
impl ::std::ops::Deref for LinuxPersonalityDomain {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<LinuxPersonalityDomain> for ::std::string::String {
    fn from(value: LinuxPersonalityDomain) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for LinuxPersonalityDomain {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::std::fmt::Display for LinuxPersonalityDomain {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
impl ::std::str::FromStr for LinuxPersonalityDomain {
    type Err = ::std::convert::Infallible;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.to_string()))
    }
}
#[doc = "`LinuxPersonalityFlag`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
#[serde(transparent)]
pub struct LinuxPersonalityFlag(pub ::std::string::String);
impl ::std::ops::Deref for LinuxPersonalityFlag {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<LinuxPersonalityFlag> for ::std::string::String {
    fn from(value: LinuxPersonalityFlag) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for LinuxPersonalityFlag {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::std::fmt::Display for LinuxPersonalityFlag {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
impl ::std::str::FromStr for LinuxPersonalityFlag {
    type Err = ::std::convert::Infallible;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.to_string()))
    }
}
#[doc = "LinuxPids for Linux cgroup 'pids' resource management (Linux 4.3)"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct LinuxPids {
    #[doc = "Maximum number of PIDs. Default is \"no limit\"."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub limit: ::std::option::Option<i64>,
}
#[doc = "LinuxRdma for Linux cgroup 'rdma' resource management (Linux 4.11)"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct LinuxRdma {
    #[doc = "Maximum number of HCA handles that can be opened. Default is \"no limit\"."]
    #[serde(
        rename = "hcaHandles",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub hca_handles: ::std::option::Option<i64>,
    #[doc = "Maximum number of HCA objects that can be created. Default is \"no limit\"."]
    #[serde(
        rename = "hcaObjects",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub hca_objects: ::std::option::Option<i64>,
}
#[doc = "LinuxResources has container runtime resource constraints"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct LinuxResources {
    #[serde(
        rename = "blockIO",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub block_io: ::std::option::Option<LinuxBlockIo>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cpu: ::std::option::Option<LinuxCpu>,
    #[doc = "Devices configures the device allowlist."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub devices: ::std::vec::Vec<LinuxDeviceCgroup>,
    #[doc = "Hugetlb limits (in bytes). Default to reservation limits if supported."]
    #[serde(
        rename = "hugepageLimits",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub hugepage_limits: ::std::vec::Vec<LinuxHugepageLimit>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub memory: ::std::option::Option<LinuxMemory>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub network: ::std::option::Option<LinuxNetwork>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub pids: ::std::option::Option<LinuxPids>,
    #[doc = "Rdma resource restriction configuration.\nLimits are a set of key value pairs that define RDMA resource limits,\nwhere the key is device name and value is resource limits."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub rdma: ::std::collections::HashMap<::std::string::String, LinuxRdma>,
    #[doc = "Unified resources."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub unified: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
}
#[doc = "LinuxThrottleDevice struct holds a `major:minor rate_per_second` pair"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct LinuxThrottleDevice {
    #[doc = "Major is the device's major number."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub major: ::std::option::Option<i64>,
    #[doc = "Minor is the device's minor number."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub minor: ::std::option::Option<i64>,
    #[doc = "Rate is the IO rate limit per cgroup per device"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub rate: ::std::option::Option<i64>,
}
#[doc = "LinuxWeightDevice struct holds a `major:minor weight` pair for weightDevice"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct LinuxWeightDevice {
    #[doc = "LeafWeight is the bandwidth rate for the device while competing with the cgroup's child cgroups, CFQ scheduler only"]
    #[serde(
        rename = "leafWeight",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub leaf_weight: ::std::option::Option<i64>,
    #[doc = "Major is the device's major number."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub major: ::std::option::Option<i64>,
    #[doc = "Minor is the device's minor number."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub minor: ::std::option::Option<i64>,
    #[doc = "Weight is the bandwidth rate for the device."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub weight: ::std::option::Option<i64>,
}
#[doc = "ListContainer describes a container suitable for listing"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ListContainer {
    #[doc = "AutoRemove"]
    #[serde(
        rename = "AutoRemove",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub auto_remove: ::std::option::Option<bool>,
    #[doc = "CIDFile specified at creation time."]
    #[serde(
        rename = "CIDFile",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cid_file: ::std::option::Option<::std::string::String>,
    #[doc = "Container command"]
    #[serde(
        rename = "Command",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub command: ::std::vec::Vec<::std::string::String>,
    #[doc = "Container creation time"]
    #[serde(
        rename = "Created",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub created: ::std::option::Option<::std::string::String>,
    #[doc = "Human-readable container creation time."]
    #[serde(
        rename = "CreatedAt",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub created_at: ::std::option::Option<::std::string::String>,
    #[doc = "If container has exited, the return code from the command"]
    #[serde(
        rename = "ExitCode",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub exit_code: ::std::option::Option<i32>,
    #[doc = "If container has exited/stopped"]
    #[serde(
        rename = "Exited",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub exited: ::std::option::Option<bool>,
    #[doc = "Time container exited"]
    #[serde(
        rename = "ExitedAt",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub exited_at: ::std::option::Option<i64>,
    #[doc = "ExposedPorts contains the ports that are exposed but not forwarded,\nsee Ports for forwarded ports.\nThe key is the port number and the string slice contains the protocols,\ni.e. \"tcp\", \"udp\" and \"sctp\"."]
    #[serde(
        rename = "ExposedPorts",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub exposed_ports: ::std::option::Option<::serde_json::Value>,
    #[doc = "The unique identifier for the container"]
    #[serde(rename = "Id", skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[doc = "Container image"]
    #[serde(
        rename = "Image",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub image: ::std::option::Option<::std::string::String>,
    #[doc = "Container image ID"]
    #[serde(
        rename = "ImageID",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub image_id: ::std::option::Option<::std::string::String>,
    #[doc = "If this container is a Pod infra container"]
    #[serde(
        rename = "IsInfra",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_infra: ::std::option::Option<bool>,
    #[doc = "Labels for container"]
    #[serde(
        rename = "Labels",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub labels: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "User volume mounts"]
    #[serde(
        rename = "Mounts",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub mounts: ::std::vec::Vec<::std::string::String>,
    #[doc = "The names assigned to the container"]
    #[serde(
        rename = "Names",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub names: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "Namespaces",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub namespaces: ::std::option::Option<ListContainerNamespaces>,
    #[doc = "The network names assigned to the container"]
    #[serde(
        rename = "Networks",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub networks: ::std::vec::Vec<::std::string::String>,
    #[doc = "The process id of the container"]
    #[serde(rename = "Pid", skip_serializing_if = "::std::option::Option::is_none")]
    pub pid: ::std::option::Option<i64>,
    #[doc = "If the container is part of Pod, the Pod ID. Requires the pod\nboolean to be set"]
    #[serde(rename = "Pod", skip_serializing_if = "::std::option::Option::is_none")]
    pub pod: ::std::option::Option<::std::string::String>,
    #[doc = "If the container is part of Pod, the Pod name. Requires the pod\nboolean to be set"]
    #[serde(
        rename = "PodName",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub pod_name: ::std::option::Option<::std::string::String>,
    #[doc = "Port mappings"]
    #[serde(
        rename = "Ports",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub ports: ::std::vec::Vec<PortMapping>,
    #[doc = "Restarts is how many times the container was restarted by its\nrestart policy. This is NOT incremented by normal container restarts\n(only by restart policy)."]
    #[serde(
        rename = "Restarts",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub restarts: ::std::option::Option<i64>,
    #[serde(
        rename = "Size",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub size: ::std::option::Option<ContainerSize>,
    #[doc = "Time when container started"]
    #[serde(
        rename = "StartedAt",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub started_at: ::std::option::Option<i64>,
    #[doc = "State of container"]
    #[serde(
        rename = "State",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub state: ::std::option::Option<::std::string::String>,
    #[doc = "Status is a human-readable approximation of a duration for json output"]
    #[serde(
        rename = "Status",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub status: ::std::option::Option<::std::string::String>,
}
#[doc = "ListContainerNamespaces contains the identifiers of the container's Linux namespaces"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ListContainerNamespaces {
    #[doc = "Cgroup namespace"]
    #[serde(
        rename = "Cgroup",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cgroup: ::std::option::Option<::std::string::String>,
    #[doc = "IPC namespace"]
    #[serde(rename = "Ipc", skip_serializing_if = "::std::option::Option::is_none")]
    pub ipc: ::std::option::Option<::std::string::String>,
    #[doc = "Mount namespace"]
    #[serde(rename = "Mnt", skip_serializing_if = "::std::option::Option::is_none")]
    pub mnt: ::std::option::Option<::std::string::String>,
    #[doc = "Network namespace"]
    #[serde(rename = "Net", skip_serializing_if = "::std::option::Option::is_none")]
    pub net: ::std::option::Option<::std::string::String>,
    #[doc = "PID namespace"]
    #[serde(
        rename = "Pidns",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub pidns: ::std::option::Option<::std::string::String>,
    #[doc = "User namespace"]
    #[serde(
        rename = "User",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub user: ::std::option::Option<::std::string::String>,
    #[doc = "UTS namespace"]
    #[serde(rename = "Uts", skip_serializing_if = "::std::option::Option::is_none")]
    pub uts: ::std::option::Option<::std::string::String>,
}
#[doc = "`ListPodContainer`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ListPodContainer {
    #[serde(rename = "Id", skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Names",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub names: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "RestartCount",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub restart_count: ::std::option::Option<i64>,
    #[serde(
        rename = "Status",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub status: ::std::option::Option<::std::string::String>,
}
#[doc = "`ListPodsReport`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ListPodsReport {
    #[serde(
        rename = "Cgroup",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cgroup: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Containers",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub containers: ::std::vec::Vec<ListPodContainer>,
    #[serde(
        rename = "Created",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub created: ::std::option::Option<::std::string::String>,
    #[serde(rename = "Id", skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "InfraId",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub infra_id: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Labels",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub labels: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(
        rename = "Name",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Namespace",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub namespace: ::std::option::Option<::std::string::String>,
    #[doc = "Network names connected to infra container"]
    #[serde(
        rename = "Networks",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub networks: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "Status",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub status: ::std::option::Option<::std::string::String>,
}
#[doc = "Volume list response"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ListResponse {
    #[doc = "List of volumes"]
    #[serde(
        rename = "Volumes",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub volumes: ::std::vec::Vec<Volume>,
    #[doc = "Warnings that occurred when fetching the list of volumes."]
    #[serde(
        rename = "Warnings",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub warnings: ::std::vec::Vec<::std::string::String>,
}
#[doc = "`LogConfig`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct LogConfig {
    #[serde(
        rename = "Config",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub config: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(
        rename = "Type",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub type_: ::std::option::Option<::std::string::String>,
}
#[doc = "LogConfig describes the logging characteristics for a container"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct LogConfigLibpod {
    #[doc = "LogDriver is the container's log driver.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub driver: ::std::option::Option<::std::string::String>,
    #[doc = "A set of options to accompany the log driver.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub options: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "LogPath is the path the container's logs will be stored at.\nOnly available if LogDriver is set to \"json-file\" or \"k8s-file\".\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub path: ::std::option::Option<::std::string::String>,
    #[doc = "Size is the maximum size of the log file\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub size: ::std::option::Option<i64>,
}
#[doc = "ManifestAddArtifactOptions provides the model for creating artifact manifests\nfor files and adding those manifests to a manifest list"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ManifestAddArtifactOptions {
    #[doc = "Annotation to add to the item in the manifest list"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub annotation: ::std::vec::Vec<::std::string::String>,
    #[doc = "Annotations to add to the item in the manifest list by a map which is preferred over Annotation"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub annotations: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "Arch overrides the architecture for the item in the manifest list"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub arch: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::collections::HashMap::is_empty")]
    pub artifact_annotations:
        ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub artifact_config: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub artifact_config_type: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub artifact_exclude_titles: ::std::option::Option<bool>,
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub artifact_files: ::std::vec::Vec<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub artifact_layer_type: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub artifact_subject: ::std::option::Option<::std::string::String>,
    #[doc = "Note to future maintainers: keep these fields synchronized with ManifestModifyOptions!"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub artifact_type: ::std::option::Option<::std::string::String>,
    #[doc = "Feature list for the item in the manifest list"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub features: ::std::vec::Vec<::std::string::String>,
    #[doc = "IndexAnnotation is a slice of key=value annotations to add to the manifest list itself"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub index_annotation: ::std::vec::Vec<::std::string::String>,
    #[doc = "IndexAnnotations is a map of key:value annotations to add to the manifest list itself, by a map which is preferred over IndexAnnotation"]
    #[serde(default, skip_serializing_if = "::std::collections::HashMap::is_empty")]
    pub index_annotations:
        ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "OS overrides the operating system for the item in the manifest list"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub os: ::std::option::Option<::std::string::String>,
    #[doc = "OS features for the item in the manifest list"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub os_features: ::std::vec::Vec<::std::string::String>,
    #[doc = "OSVersion overrides the operating system for the item in the manifest list"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub os_version: ::std::option::Option<::std::string::String>,
    #[doc = "IndexSubject is a subject value to set in the manifest list itself"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub subject: ::std::option::Option<::std::string::String>,
    #[doc = "Variant for the item in the manifest list"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub variant: ::std::option::Option<::std::string::String>,
}
#[doc = "ManifestAddOptions provides model for adding digests to manifest list"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ManifestAddOptions {
    #[doc = "True when operating on a list to include all images"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub all: ::std::option::Option<bool>,
    #[doc = "Annotation to add to the item in the manifest list"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub annotation: ::std::vec::Vec<::std::string::String>,
    #[doc = "Annotations to add to the item in the manifest list by a map which is preferred over Annotation"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub annotations: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "Arch overrides the architecture for the item in the manifest list"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub arch: ::std::option::Option<::std::string::String>,
    #[doc = "Feature list for the item in the manifest list"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub features: ::std::vec::Vec<::std::string::String>,
    #[doc = "Images is an optional list of image references to add to manifest list"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub images: ::std::vec::Vec<::std::string::String>,
    #[doc = "IndexAnnotation is a slice of key=value annotations to add to the manifest list itself"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub index_annotation: ::std::vec::Vec<::std::string::String>,
    #[doc = "IndexAnnotations is a map of key:value annotations to add to the manifest list itself, by a map which is preferred over IndexAnnotation"]
    #[serde(default, skip_serializing_if = "::std::collections::HashMap::is_empty")]
    pub index_annotations:
        ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "OS overrides the operating system for the item in the manifest list"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub os: ::std::option::Option<::std::string::String>,
    #[doc = "OS features for the item in the manifest list"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub os_features: ::std::vec::Vec<::std::string::String>,
    #[doc = "OSVersion overrides the operating system for the item in the manifest list"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub os_version: ::std::option::Option<::std::string::String>,
    #[doc = "IndexSubject is a subject value to set in the manifest list itself"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub subject: ::std::option::Option<::std::string::String>,
    #[doc = "Variant for the item in the manifest list"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub variant: ::std::option::Option<::std::string::String>,
}
#[doc = "ManifestAnnotateOptions provides model for annotating manifest list"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ManifestAnnotateOptions {
    #[doc = "Annotation to add to the item in the manifest list"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub annotation: ::std::vec::Vec<::std::string::String>,
    #[doc = "Annotations to add to the item in the manifest list by a map which is preferred over Annotation"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub annotations: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "Arch overrides the architecture for the item in the manifest list"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub arch: ::std::option::Option<::std::string::String>,
    #[doc = "Feature list for the item in the manifest list"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub features: ::std::vec::Vec<::std::string::String>,
    #[doc = "IndexAnnotation is a slice of key=value annotations to add to the manifest list itself"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub index_annotation: ::std::vec::Vec<::std::string::String>,
    #[doc = "IndexAnnotations is a map of key:value annotations to add to the manifest list itself, by a map which is preferred over IndexAnnotation"]
    #[serde(default, skip_serializing_if = "::std::collections::HashMap::is_empty")]
    pub index_annotations:
        ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "OS overrides the operating system for the item in the manifest list"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub os: ::std::option::Option<::std::string::String>,
    #[doc = "OS features for the item in the manifest list"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub os_features: ::std::vec::Vec<::std::string::String>,
    #[doc = "OSVersion overrides the operating system for the item in the manifest list"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub os_version: ::std::option::Option<::std::string::String>,
    #[doc = "IndexSubject is a subject value to set in the manifest list itself"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub subject: ::std::option::Option<::std::string::String>,
    #[doc = "Variant for the item in the manifest list"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub variant: ::std::option::Option<::std::string::String>,
}
#[doc = "`ManifestKind`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
#[serde(transparent)]
pub struct ManifestKind(pub ::std::string::String);
impl ::std::ops::Deref for ManifestKind {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ManifestKind> for ::std::string::String {
    fn from(value: ManifestKind) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for ManifestKind {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::std::fmt::Display for ManifestKind {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
impl ::std::str::FromStr for ManifestKind {
    type Err = ::std::convert::Infallible;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.to_string()))
    }
}
#[doc = "swagger 2.0 does not support oneOf for schema validation.\n\nOperation \"update\" uses all fields.\nOperation \"remove\" uses fields: Operation and Images\nOperation \"annotate\" uses fields: Operation and Annotations"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ManifestModifyOptions {
    #[doc = "True when operating on a list to include all images"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub all: ::std::option::Option<bool>,
    #[doc = "Annotation to add to the item in the manifest list"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub annotation: ::std::vec::Vec<::std::string::String>,
    #[doc = "Annotations to add to the item in the manifest list by a map which is preferred over Annotation"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub annotations: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "Arch overrides the architecture for the item in the manifest list"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub arch: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::collections::HashMap::is_empty")]
    pub artifact_annotations:
        ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub artifact_config: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub artifact_config_type: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub artifact_exclude_titles: ::std::option::Option<bool>,
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub artifact_files: ::std::vec::Vec<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub artifact_layer_type: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub artifact_subject: ::std::option::Option<::std::string::String>,
    #[doc = "The following are all of the fields from ManifestAddArtifactOptions.\nWe can't just embed the whole structure because it embeds a\nManifestAnnotateOptions, which would conflict with the one that\nManifestAddOptions embeds."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub artifact_type: ::std::option::Option<::std::string::String>,
    #[doc = "Feature list for the item in the manifest list"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub features: ::std::vec::Vec<::std::string::String>,
    #[doc = "Images is an optional list of image references to add to manifest list"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub images: ::std::vec::Vec<::std::string::String>,
    #[doc = "IndexAnnotation is a slice of key=value annotations to add to the manifest list itself"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub index_annotation: ::std::vec::Vec<::std::string::String>,
    #[doc = "IndexAnnotations is a map of key:value annotations to add to the manifest list itself, by a map which is preferred over IndexAnnotation"]
    #[serde(default, skip_serializing_if = "::std::collections::HashMap::is_empty")]
    pub index_annotations:
        ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub operation: ::std::option::Option<::std::string::String>,
    #[doc = "OS overrides the operating system for the item in the manifest list"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub os: ::std::option::Option<::std::string::String>,
    #[doc = "OS features for the item in the manifest list"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub os_features: ::std::vec::Vec<::std::string::String>,
    #[doc = "OSVersion overrides the operating system for the item in the manifest list"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub os_version: ::std::option::Option<::std::string::String>,
    #[doc = "IndexSubject is a subject value to set in the manifest list itself"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub subject: ::std::option::Option<::std::string::String>,
    #[doc = "Variant for the item in the manifest list"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub variant: ::std::option::Option<::std::string::String>,
}
#[doc = "`ManifestModifyReport`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ManifestModifyReport {
    #[doc = "Errors associated with operation"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub errors: ::std::vec::Vec<::std::string::String>,
    #[doc = "Files added to manifest list, otherwise not provided."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub files: ::std::vec::Vec<::std::string::String>,
    #[doc = "Manifest List ID"]
    #[serde(rename = "Id", skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[doc = "Images added to or removed from manifest list, otherwise not provided."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub images: ::std::vec::Vec<::std::string::String>,
}
#[doc = "`ManifestPushReport`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ManifestPushReport {
    #[doc = "Error contains text of errors from pushing"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    #[doc = "ID of the pushed manifest"]
    #[serde(rename = "Id", skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[doc = "Stream used to provide push progress"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub stream: ::std::option::Option<::std::string::String>,
}
#[doc = "ManifestRemoveOptions provides the model for removing digests from a manifest"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct ManifestRemoveOptions(pub ::serde_json::Map<::std::string::String, ::serde_json::Value>);
impl ::std::ops::Deref for ManifestRemoveOptions {
    type Target = ::serde_json::Map<::std::string::String, ::serde_json::Value>;
    fn deref(&self) -> &::serde_json::Map<::std::string::String, ::serde_json::Value> {
        &self.0
    }
}
impl ::std::convert::From<ManifestRemoveOptions>
    for ::serde_json::Map<::std::string::String, ::serde_json::Value>
{
    fn from(value: ManifestRemoveOptions) -> Self {
        value.0
    }
}
impl ::std::convert::From<::serde_json::Map<::std::string::String, ::serde_json::Value>>
    for ManifestRemoveOptions
{
    fn from(value: ::serde_json::Map<::std::string::String, ::serde_json::Value>) -> Self {
        Self(value)
    }
}
#[doc = "`ManifestRemoveReport`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ManifestRemoveReport {
    #[doc = "Deleted manifest list."]
    #[serde(
        rename = "Deleted",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub deleted: ::std::vec::Vec<::std::string::String>,
    #[doc = "Errors associated with operation"]
    #[serde(
        rename = "Errors",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub errors: ::std::vec::Vec<::std::string::String>,
    #[doc = "ExitCode describes the exit codes as described in the `podman rmi`\nman page."]
    #[serde(
        rename = "ExitCode",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub exit_code: ::std::option::Option<i64>,
    #[doc = "Untagged images. Can be longer than Deleted."]
    #[serde(
        rename = "Untagged",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub untagged: ::std::vec::Vec<::std::string::String>,
}
#[doc = "`ManifestSummary`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct ManifestSummary {
    #[serde(
        rename = "AttestationData",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub attestation_data: ::std::option::Option<AttestationProperties>,
    #[doc = "Indicates whether all the child content (image config, layers) is\nfully available locally"]
    #[serde(rename = "Available")]
    pub available: bool,
    #[serde(rename = "Descriptor")]
    pub descriptor: Descriptor,
    #[doc = "ID is the content-addressable ID of an image and is the same as the\ndigest of the image manifest."]
    #[serde(rename = "ID")]
    pub id: ::std::string::String,
    #[serde(
        rename = "ImageData",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub image_data: ::std::option::Option<ImageProperties>,
    #[serde(rename = "Kind")]
    pub kind: ManifestKind,
    #[serde(rename = "Size")]
    pub size: ManifestSummarySize,
}
#[doc = "Size is the size information of the content related to this manifest.\nNote: These sizes only take the locally available content into account."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ManifestSummarySize {
    #[doc = "Content is the size (in bytes) of all the locally present\ncontent in the content store (e.g. image config, layers)\nreferenced by this manifest and its children.\nThis only includes blobs in the content store."]
    #[serde(
        rename = "Content",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub content: ::std::option::Option<i64>,
    #[doc = "Total is the total size (in bytes) of all the locally present\ndata (both distributable and non-distributable) that's related to\nthis manifest and its children.\nThis equal to the sum of [Content] size AND all the sizes in the\n[Size] struct present in the Kind-specific data struct.\nFor example, for an image kind (Kind == ManifestKindImage),\nthis would include the size of the image content and unpacked\nimage snapshots ([Size.Content] + [ImageData.Size.Unpacked])."]
    #[serde(
        rename = "Total",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub total: ::std::option::Option<i64>,
}
#[doc = "`Meta`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct Meta {
    #[serde(
        rename = "CreatedAt",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub created_at: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "UpdatedAt",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub updated_at: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Version",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub version: ::std::option::Option<Version>,
}
#[doc = "`Metadata`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct Metadata {
    #[doc = "LastTagTime is the date and time at which the image was last tagged."]
    #[serde(
        rename = "LastTagTime",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub last_tag_time: ::std::option::Option<::std::string::String>,
}
#[doc = "`Mount`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct Mount {
    #[serde(
        rename = "BindOptions",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub bind_options: ::std::option::Option<BindOptions>,
    #[serde(
        rename = "ClusterOptions",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cluster_options: ::std::option::Option<ClusterOptions>,
    #[serde(
        rename = "Consistency",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub consistency: ::std::option::Option<Consistency>,
    #[serde(
        rename = "ReadOnly",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub read_only: ::std::option::Option<bool>,
    #[doc = "Source specifies the name of the mount. Depending on mount type, this\nmay be a volume name or a host path, or even ignored.\nSource is not supported for tmpfs (must be an empty value)"]
    #[serde(
        rename = "Source",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub source: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Target",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub target: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "TmpfsOptions",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub tmpfs_options: ::std::option::Option<TmpfsOptions>,
    #[serde(
        rename = "Type",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub type_: ::std::option::Option<Type>,
    #[serde(
        rename = "VolumeOptions",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub volume_options: ::std::option::Option<VolumeOptions>,
}
#[doc = "This is used for reporting the mountpoints in use by a container."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct MountPoint {
    #[doc = "Destination is the path relative to the container root (`/`) where the\nSource is mounted inside the container."]
    #[serde(
        rename = "Destination",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub destination: ::std::option::Option<::std::string::String>,
    #[doc = "Driver is the volume driver used to create the volume (if it is a volume)."]
    #[serde(
        rename = "Driver",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub driver: ::std::option::Option<::std::string::String>,
    #[doc = "Mode is a comma separated list of options supplied by the user when\ncreating the bind/volume mount.\n\nThe default is platform-specific (`\"z\"` on Linux, empty on Windows)."]
    #[serde(
        rename = "Mode",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub mode: ::std::option::Option<::std::string::String>,
    #[doc = "Name is the name reference to the underlying data defined by `Source`\ne.g., the volume name."]
    #[serde(
        rename = "Name",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Propagation",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub propagation: ::std::option::Option<Propagation>,
    #[doc = "RW indicates whether the mount is mounted writable (read-write)."]
    #[serde(rename = "RW", skip_serializing_if = "::std::option::Option::is_none")]
    pub rw: ::std::option::Option<bool>,
    #[doc = "Source is the source location of the mount.\n\nFor volumes, this contains the storage location of the volume (within\n`/var/lib/docker/volumes/`). For bind-mounts, and `npipe`, this contains\nthe source (host) part of the bind-mount. For `tmpfs` mount points, this\nfield is empty."]
    #[serde(
        rename = "Source",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub source: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Type",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub type_: ::std::option::Option<Type>,
}
#[doc = "NamedVolume holds information about a named volume that will be mounted into\nthe container."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct NamedVolume {
    #[doc = "Destination to mount the named volume within the container. Must be\nan absolute path. Path will be created if it does not exist."]
    #[serde(
        rename = "Dest",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub dest: ::std::option::Option<::std::string::String>,
    #[doc = "IsAnonymous sets the named volume as anonymous even if it has a name\nThis is used for emptyDir volumes from a kube yaml"]
    #[serde(
        rename = "IsAnonymous",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_anonymous: ::std::option::Option<bool>,
    #[doc = "Name is the name of the named volume to be mounted. May be empty.\nIf empty, a new named volume with a pseudorandomly generated name\nwill be mounted at the given destination."]
    #[serde(
        rename = "Name",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
    #[doc = "Options are options that the named volume will be mounted with."]
    #[serde(
        rename = "Options",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub options: ::std::vec::Vec<::std::string::String>,
    #[doc = "SubPath stores the sub directory of the named volume to be mounted in the container"]
    #[serde(
        rename = "SubPath",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub sub_path: ::std::option::Option<::std::string::String>,
}
#[doc = "Namespace describes the namespace"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct Namespace {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub nsmode: ::std::option::Option<NamespaceMode>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub value: ::std::option::Option<::std::string::String>,
}
#[doc = "`NamespaceMode`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
#[serde(transparent)]
pub struct NamespaceMode(pub ::std::string::String);
impl ::std::ops::Deref for NamespaceMode {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<NamespaceMode> for ::std::string::String {
    fn from(value: NamespaceMode) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for NamespaceMode {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::std::fmt::Display for NamespaceMode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
impl ::std::str::FromStr for NamespaceMode {
    type Err = ::std::convert::Infallible;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.to_string()))
    }
}
#[doc = "`NetAddress`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct NetAddress {
    #[doc = "Gateway for the network. This can be empty if there is no gateway, e.g. internal network."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub gateway: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub ipnet: ::std::option::Option<IpNet>,
}
#[doc = "`NetInterface`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct NetInterface {
    #[doc = "MacAddress for this Interface."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub mac_address: ::std::option::Option<::std::string::String>,
    #[doc = "Subnets list of assigned subnets with their gateway."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub subnets: ::std::vec::Vec<NetAddress>,
}
#[doc = "NetOptions reflect the shared network options between\npods and containers"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct NetOptions {
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub dns_option: ::std::vec::Vec<::std::string::String>,
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub dns_search: ::std::vec::Vec<::std::string::String>,
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub dns_server: ::std::vec::Vec<::std::string::String>,
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub hostadd: ::std::vec::Vec<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub hosts_file: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub netns: ::std::option::Option<Namespace>,
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub network_alias: ::std::vec::Vec<::std::string::String>,
    #[doc = "NetworkOptions are additional options for each network"]
    #[serde(default, skip_serializing_if = "::std::collections::HashMap::is_empty")]
    pub network_options:
        ::std::collections::HashMap<::std::string::String, ::std::vec::Vec<::std::string::String>>,
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub networks: ::std::collections::HashMap<::std::string::String, PerNetworkOptions>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub no_manage_hostname: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub no_manage_hosts: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub no_manage_resolv_conf: ::std::option::Option<bool>,
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub portmappings: ::std::vec::Vec<PortMapping>,
}
#[doc = "`Network`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct Network {
    #[doc = "Created contains the timestamp when this network was created."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub created: ::std::option::Option<::std::string::String>,
    #[doc = "DNSEnabled is whether name resolution is active for container on\nthis Network. Only supported with the bridge driver."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub dns_enabled: ::std::option::Option<bool>,
    #[doc = "Driver for this Network, e.g. bridge, macvlan..."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub driver: ::std::option::Option<::std::string::String>,
    #[doc = "ID of the Network."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[doc = "Internal is whether the Network should not have external routes\nto public or other Networks."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub internal: ::std::option::Option<bool>,
    #[doc = "IPAMOptions contains options used for the ip assignment."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub ipam_options: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "IPv6Enabled if set to true an ipv6 subnet should be created for this net."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub ipv6_enabled: ::std::option::Option<bool>,
    #[doc = "Labels is a set of key-value labels that have been applied to the\nNetwork."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub labels: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "Name of the Network."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    #[doc = "List of custom DNS server for podman's DNS resolver at network level,\nall the containers attached to this network will consider resolvers\nconfigured at network level."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub network_dns_servers: ::std::vec::Vec<::std::string::String>,
    #[doc = "NetworkInterface is the network interface name on the host."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub network_interface: ::std::option::Option<::std::string::String>,
    #[doc = "Options is a set of key-value options that have been applied to\nthe Network."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub options: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "Routes to use for this network."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub routes: ::std::vec::Vec<Route>,
    #[doc = "Subnets to use for this network."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub subnets: ::std::vec::Vec<Subnet>,
}
#[doc = "`NetworkBackend`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
#[serde(transparent)]
pub struct NetworkBackend(pub ::std::string::String);
impl ::std::ops::Deref for NetworkBackend {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<NetworkBackend> for ::std::string::String {
    fn from(value: NetworkBackend) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for NetworkBackend {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::std::fmt::Display for NetworkBackend {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
impl ::std::str::FromStr for NetworkBackend {
    type Err = ::std::convert::Infallible;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.to_string()))
    }
}
#[doc = "NetworkConnectOptions describes options for connecting\na container to a network"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct NetworkConnectOptions {
    #[doc = "Aliases contains a list of names which the dns server should resolve\nto this container. Should only be set when DNSEnabled is true on the Network.\nIf aliases are set but there is no dns support for this network the\nnetwork interface implementation should ignore this and NOT error.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub aliases: ::std::vec::Vec<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub container: ::std::option::Option<::std::string::String>,
    #[doc = "InterfaceName for this container. Required in the backend.\nOptional in the frontend. Will be filled with ethX (where X is a integer) when empty."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub interface_name: ::std::option::Option<::std::string::String>,
    #[doc = "Driver-specific options for this container."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub options: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "StaticIPs for this container. Optional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub static_ips: ::std::vec::Vec<::std::string::String>,
    #[doc = "StaticMac for this container. Optional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub static_mac: ::std::option::Option<::std::string::String>,
}
#[doc = "`NetworkContainerInfo`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct NetworkContainerInfo {
    #[doc = "Interfaces configured for this container with their addresses"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub interfaces: ::std::collections::HashMap<::std::string::String, NetInterface>,
    #[doc = "Name of the container"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
}
#[doc = "Network create"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct NetworkCreateLibpod {
    #[doc = "Created contains the timestamp when this network was created."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub created: ::std::option::Option<::std::string::String>,
    #[doc = "DNSEnabled is whether name resolution is active for container on\nthis Network. Only supported with the bridge driver."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub dns_enabled: ::std::option::Option<bool>,
    #[doc = "Driver for this Network, e.g. bridge, macvlan..."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub driver: ::std::option::Option<::std::string::String>,
    #[doc = "ID of the Network."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[doc = "Internal is whether the Network should not have external routes\nto public or other Networks."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub internal: ::std::option::Option<bool>,
    #[doc = "IPAMOptions contains options used for the ip assignment."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub ipam_options: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "IPv6Enabled if set to true an ipv6 subnet should be created for this net."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub ipv6_enabled: ::std::option::Option<bool>,
    #[doc = "Labels is a set of key-value labels that have been applied to the\nNetwork."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub labels: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "Name of the Network."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    #[doc = "List of custom DNS server for podman's DNS resolver at network level,\nall the containers attached to this network will consider resolvers\nconfigured at network level."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub network_dns_servers: ::std::vec::Vec<::std::string::String>,
    #[doc = "NetworkInterface is the network interface name on the host."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub network_interface: ::std::option::Option<::std::string::String>,
    #[doc = "Options is a set of key-value options that have been applied to\nthe Network."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub options: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "Routes to use for this network."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub routes: ::std::vec::Vec<Route>,
    #[doc = "Subnets to use for this network."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub subnets: ::std::vec::Vec<Subnet>,
}
#[doc = "`NetworkInfo`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct NetworkInfo {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub backend: ::std::option::Option<NetworkBackend>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub dns: ::std::option::Option<DnsNetworkInfo>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub package: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub path: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub version: ::std::option::Option<::std::string::String>,
}
#[doc = "`NetworkInspectReport`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct NetworkInspectReport {
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub containers: ::std::collections::HashMap<::std::string::String, NetworkContainerInfo>,
    #[doc = "Created contains the timestamp when this network was created."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub created: ::std::option::Option<::std::string::String>,
    #[doc = "DNSEnabled is whether name resolution is active for container on\nthis Network. Only supported with the bridge driver."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub dns_enabled: ::std::option::Option<bool>,
    #[doc = "Driver for this Network, e.g. bridge, macvlan..."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub driver: ::std::option::Option<::std::string::String>,
    #[doc = "ID of the Network."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[doc = "Internal is whether the Network should not have external routes\nto public or other Networks."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub internal: ::std::option::Option<bool>,
    #[doc = "IPAMOptions contains options used for the ip assignment."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub ipam_options: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "IPv6Enabled if set to true an ipv6 subnet should be created for this net."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub ipv6_enabled: ::std::option::Option<bool>,
    #[doc = "Labels is a set of key-value labels that have been applied to the\nNetwork."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub labels: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "Name of the Network."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    #[doc = "List of custom DNS server for podman's DNS resolver at network level,\nall the containers attached to this network will consider resolvers\nconfigured at network level."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub network_dns_servers: ::std::vec::Vec<::std::string::String>,
    #[doc = "NetworkInterface is the network interface name on the host."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub network_interface: ::std::option::Option<::std::string::String>,
    #[doc = "Options is a set of key-value options that have been applied to\nthe Network."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub options: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "Routes to use for this network."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub routes: ::std::vec::Vec<Route>,
    #[doc = "Subnets to use for this network."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub subnets: ::std::vec::Vec<Subnet>,
}
#[doc = "`NetworkMode`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
#[serde(transparent)]
pub struct NetworkMode(pub ::std::string::String);
impl ::std::ops::Deref for NetworkMode {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<NetworkMode> for ::std::string::String {
    fn from(value: NetworkMode) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for NetworkMode {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::std::fmt::Display for NetworkMode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
impl ::std::str::FromStr for NetworkMode {
    type Err = ::std::convert::Infallible;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.to_string()))
    }
}
#[doc = "NetworkPruneReport containers the name of network and an error\nassociated in its pruning (removal)"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct NetworkPruneReport {
    #[serde(
        rename = "Error",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub error: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Name",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
}
#[doc = "NetworkRmReport describes the results of network removal"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct NetworkRmReport {
    #[serde(rename = "Err", skip_serializing_if = "::std::option::Option::is_none")]
    pub err: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Name",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
}
#[doc = "NetworkSettings exposes the network settings in the api"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct NetworkSettings {
    #[serde(
        rename = "Bridge",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub bridge: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "EndpointID",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub endpoint_id: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Gateway",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub gateway: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "GlobalIPv6Address",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub global_i_pv6_address: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "GlobalIPv6PrefixLen",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub global_i_pv6_prefix_len: ::std::option::Option<i64>,
    #[doc = "HairpinMode specifies if hairpin NAT should be enabled on the virtual interface\n\nDeprecated: This field is never set and will be removed in a future release."]
    #[serde(
        rename = "HairpinMode",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub hairpin_mode: ::std::option::Option<bool>,
    #[serde(
        rename = "IPv6Gateway",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub i_pv6_gateway: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "IPAddress",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub ip_address: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "IPPrefixLen",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub ip_prefix_len: ::std::option::Option<i64>,
    #[doc = "LinkLocalIPv6Address is an IPv6 unicast address using the link-local prefix\n\nDeprecated: This field is never set and will be removed in a future release."]
    #[serde(
        rename = "LinkLocalIPv6Address",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub link_local_i_pv6_address: ::std::option::Option<::std::string::String>,
    #[doc = "LinkLocalIPv6PrefixLen is the prefix length of an IPv6 unicast address\n\nDeprecated: This field is never set and will be removed in a future release."]
    #[serde(
        rename = "LinkLocalIPv6PrefixLen",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub link_local_i_pv6_prefix_len: ::std::option::Option<i64>,
    #[serde(
        rename = "MacAddress",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub mac_address: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Networks",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub networks: ::std::collections::HashMap<::std::string::String, EndpointSettings>,
    #[serde(
        rename = "Ports",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub ports: ::std::option::Option<PortMap>,
    #[serde(
        rename = "SandboxID",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub sandbox_id: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "SandboxKey",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub sandbox_key: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "SecondaryIPv6Addresses",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub secondary_i_pv6_addresses: ::std::vec::Vec<Address>,
    #[serde(
        rename = "SecondaryIPAddresses",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub secondary_ip_addresses: ::std::vec::Vec<Address>,
}
#[doc = "NetworkUpdateOptions describes options to update a network"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct NetworkUpdateOptions {
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub adddnsservers: ::std::vec::Vec<::std::string::String>,
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub removednsservers: ::std::vec::Vec<::std::string::String>,
}
#[doc = "NetworkingConfig represents the container's networking configuration for each of its interfaces\nCarries the networking configs specified in the `docker run` and `docker network connect` commands"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct NetworkingConfig {
    #[serde(
        rename = "EndpointsConfig",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub endpoints_config: ::std::collections::HashMap<::std::string::String, EndpointSettings>,
}
#[doc = "OCIRuntimeInfo describes the runtime (crun or runc) being\nused with podman"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct OciRuntimeInfo {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub package: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub path: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub version: ::std::option::Option<::std::string::String>,
}
#[doc = "OverlayVolume holds information about an overlay volume that will be mounted into\nthe container."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct OverlayVolume {
    #[doc = "Destination is the absolute path where the mount will be placed in the container."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub destination: ::std::option::Option<::std::string::String>,
    #[doc = "Options holds overlay volume options."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub options: ::std::vec::Vec<::std::string::String>,
    #[doc = "Source specifies the source path of the mount."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub source: ::std::option::Option<::std::string::String>,
}
#[doc = "PastaInfo describes the pasta executable that is being used"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct PastaInfo {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub executable: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub package: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub version: ::std::option::Option<::std::string::String>,
}
#[doc = "PeerInfo represents one peer of an overlay network"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct PeerInfo {
    #[serde(rename = "IP", skip_serializing_if = "::std::option::Option::is_none")]
    pub ip: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Name",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
}
#[doc = "`PerNetworkOptions`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct PerNetworkOptions {
    #[doc = "Aliases contains a list of names which the dns server should resolve\nto this container. Should only be set when DNSEnabled is true on the Network.\nIf aliases are set but there is no dns support for this network the\nnetwork interface implementation should ignore this and NOT error.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub aliases: ::std::vec::Vec<::std::string::String>,
    #[doc = "InterfaceName for this container. Required in the backend.\nOptional in the frontend. Will be filled with ethX (where X is a integer) when empty."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub interface_name: ::std::option::Option<::std::string::String>,
    #[doc = "Driver-specific options for this container."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub options: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "StaticIPs for this container. Optional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub static_ips: ::std::vec::Vec<::std::string::String>,
    #[doc = "StaticMac for this container. Optional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub static_mac: ::std::option::Option<::std::string::String>,
}
#[doc = "`PidMode`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
#[serde(transparent)]
pub struct PidMode(pub ::std::string::String);
impl ::std::ops::Deref for PidMode {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<PidMode> for ::std::string::String {
    fn from(value: PidMode) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for PidMode {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::std::fmt::Display for PidMode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
impl ::std::str::FromStr for PidMode {
    type Err = ::std::convert::Infallible;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.to_string()))
    }
}
#[doc = "`Platform`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct Platform {
    #[doc = "Architecture field specifies the CPU architecture, for example\n`amd64` or `ppc64le`."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub architecture: ::std::option::Option<::std::string::String>,
    #[doc = "OS specifies the operating system, for example `linux` or `windows`."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub os: ::std::option::Option<::std::string::String>,
    #[doc = "OSFeatures is an optional field specifying an array of strings,\neach listing a required OS feature (for example on Windows `win32k`)."]
    #[serde(
        rename = "os.features",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub os_features: ::std::vec::Vec<::std::string::String>,
    #[doc = "OSVersion is an optional field specifying the operating system\nversion, for example on Windows `10.0.14393.1066`."]
    #[serde(
        rename = "os.version",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub os_version: ::std::option::Option<::std::string::String>,
    #[doc = "Variant is an optional field specifying a variant of the CPU, for\nexample `v7` to specify ARMv7 when architecture is `arm`."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub variant: ::std::option::Option<::std::string::String>,
}
#[doc = "`PlayKubePod`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct PlayKubePod {
    #[doc = "ContainerErrors - any errors that occurred while starting containers\nin the pod."]
    #[serde(
        rename = "ContainerErrors",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub container_errors: ::std::vec::Vec<::std::string::String>,
    #[doc = "Containers - the IDs of the containers running in the created pod."]
    #[serde(
        rename = "Containers",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub containers: ::std::vec::Vec<::std::string::String>,
    #[doc = "ID - ID of the pod created as a result of play kube."]
    #[serde(rename = "ID", skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[doc = "InitContainers - the IDs of the init containers to be run in the created pod."]
    #[serde(
        rename = "InitContainers",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub init_containers: ::std::vec::Vec<::std::string::String>,
    #[doc = "Logs - non-fatal errors and log messages while processing."]
    #[serde(
        rename = "Logs",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub logs: ::std::vec::Vec<::std::string::String>,
}
#[doc = "`PlayKubeReport`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct PlayKubeReport {
    #[doc = "If set, exit with the specified exit code."]
    #[serde(
        rename = "ExitCode",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub exit_code: ::std::option::Option<i32>,
    #[doc = "Pods - pods created by play kube."]
    #[serde(
        rename = "Pods",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub pods: ::std::vec::Vec<PlayKubePod>,
    #[serde(
        rename = "RmReport",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub rm_report: ::std::vec::Vec<PodRmReport>,
    #[serde(
        rename = "SecretRmReport",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub secret_rm_report: ::std::vec::Vec<SecretRmReport>,
    #[doc = "Secrets - secrets created by play kube"]
    #[serde(
        rename = "Secrets",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub secrets: ::std::vec::Vec<PlaySecret>,
    #[doc = "ServiceContainerID - ID of the service container if one is created"]
    #[serde(
        rename = "ServiceContainerID",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub service_container_id: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "StopReport",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub stop_report: ::std::vec::Vec<PodStopReport>,
    #[serde(
        rename = "VolumeRmReport",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub volume_rm_report: ::std::vec::Vec<VolumeRmReport>,
    #[doc = "Volumes - volumes created by play kube."]
    #[serde(
        rename = "Volumes",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub volumes: ::std::vec::Vec<PlayKubeVolume>,
}
#[doc = "`PlayKubeVolume`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct PlayKubeVolume {
    #[doc = "Name - Name of the volume created by play kube."]
    #[serde(
        rename = "Name",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
}
#[doc = "`PlaySecret`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct PlaySecret {
    #[serde(
        rename = "CreateReport",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub create_report: ::std::option::Option<SecretCreateReport>,
}
#[doc = "Plugin A plugin for the Engine API"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct Plugin {
    #[serde(rename = "Config")]
    pub config: PluginConfig,
    #[doc = "True if the plugin is running. False if the plugin is not running, only installed."]
    #[serde(rename = "Enabled")]
    pub enabled: bool,
    #[doc = "Id"]
    #[serde(rename = "Id", skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[doc = "name"]
    #[serde(rename = "Name")]
    pub name: ::std::string::String,
    #[doc = "plugin remote reference used to push/pull the plugin"]
    #[serde(
        rename = "PluginReference",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub plugin_reference: ::std::option::Option<::std::string::String>,
    #[serde(rename = "Settings")]
    pub settings: PluginSettings,
}
#[doc = "`PluginConfig`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct PluginConfig {
    #[serde(rename = "Args")]
    pub args: PluginConfigArgs,
    #[doc = "description"]
    #[serde(rename = "Description")]
    pub description: ::std::string::String,
    #[doc = "Docker Version used to create the plugin"]
    #[serde(
        rename = "DockerVersion",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub docker_version: ::std::option::Option<::std::string::String>,
    #[doc = "documentation"]
    #[serde(rename = "Documentation")]
    pub documentation: ::std::string::String,
    #[doc = "entrypoint"]
    #[serde(deserialize_with = "null_default", rename = "Entrypoint")]
    pub entrypoint: ::std::vec::Vec<::std::string::String>,
    #[doc = "env"]
    #[serde(deserialize_with = "null_default", rename = "Env")]
    pub env: ::std::vec::Vec<PluginEnv>,
    #[serde(rename = "Interface")]
    pub interface: PluginConfigInterface,
    #[doc = "ipc host"]
    #[serde(rename = "IpcHost")]
    pub ipc_host: bool,
    #[serde(rename = "Linux")]
    pub linux: PluginConfigLinux,
    #[doc = "mounts"]
    #[serde(deserialize_with = "null_default", rename = "Mounts")]
    pub mounts: ::std::vec::Vec<PluginMount>,
    #[serde(rename = "Network")]
    pub network: PluginConfigNetwork,
    #[doc = "pid host"]
    #[serde(rename = "PidHost")]
    pub pid_host: bool,
    #[doc = "propagated mount"]
    #[serde(rename = "PropagatedMount")]
    pub propagated_mount: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub rootfs: ::std::option::Option<PluginConfigRootfs>,
    #[serde(
        rename = "User",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub user: ::std::option::Option<PluginConfigUser>,
    #[doc = "work dir"]
    #[serde(rename = "WorkDir")]
    pub work_dir: ::std::string::String,
}
#[doc = "PluginConfigArgs plugin config args"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct PluginConfigArgs {
    #[doc = "description"]
    #[serde(rename = "Description")]
    pub description: ::std::string::String,
    #[doc = "name"]
    #[serde(rename = "Name")]
    pub name: ::std::string::String,
    #[doc = "settable"]
    #[serde(deserialize_with = "null_default", rename = "Settable")]
    pub settable: ::std::vec::Vec<::std::string::String>,
    #[doc = "value"]
    #[serde(deserialize_with = "null_default", rename = "Value")]
    pub value: ::std::vec::Vec<::std::string::String>,
}
#[doc = "PluginConfigInterface The interface between Docker and the plugin"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct PluginConfigInterface {
    #[doc = "Protocol to use for clients connecting to the plugin."]
    #[serde(
        rename = "ProtocolScheme",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub protocol_scheme: ::std::option::Option<::std::string::String>,
    #[doc = "socket"]
    #[serde(rename = "Socket")]
    pub socket: ::std::string::String,
    #[doc = "types"]
    #[serde(deserialize_with = "null_default", rename = "Types")]
    pub types: ::std::vec::Vec<PluginInterfaceType>,
}
#[doc = "PluginConfigLinux plugin config linux"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct PluginConfigLinux {
    #[doc = "allow all devices"]
    #[serde(rename = "AllowAllDevices")]
    pub allow_all_devices: bool,
    #[doc = "capabilities"]
    #[serde(deserialize_with = "null_default", rename = "Capabilities")]
    pub capabilities: ::std::vec::Vec<::std::string::String>,
    #[doc = "devices"]
    #[serde(deserialize_with = "null_default", rename = "Devices")]
    pub devices: ::std::vec::Vec<PluginDevice>,
}
#[doc = "PluginConfigNetwork plugin config network"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct PluginConfigNetwork {
    #[doc = "type"]
    #[serde(rename = "Type")]
    pub type_: ::std::string::String,
}
#[doc = "PluginConfigRootfs plugin config rootfs"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct PluginConfigRootfs {
    #[doc = "diff ids"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub diff_ids: ::std::vec::Vec<::std::string::String>,
    #[doc = "type"]
    #[serde(
        rename = "type",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub type_: ::std::option::Option<::std::string::String>,
}
#[doc = "PluginConfigUser plugin config user"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct PluginConfigUser {
    #[doc = "g ID"]
    #[serde(rename = "GID", skip_serializing_if = "::std::option::Option::is_none")]
    pub gid: ::std::option::Option<i64>,
    #[doc = "UID"]
    #[serde(rename = "UID", skip_serializing_if = "::std::option::Option::is_none")]
    pub uid: ::std::option::Option<i64>,
}
#[doc = "PluginDevice plugin device"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct PluginDevice {
    #[doc = "description"]
    #[serde(rename = "Description")]
    pub description: ::std::string::String,
    #[doc = "name"]
    #[serde(rename = "Name")]
    pub name: ::std::string::String,
    #[doc = "path"]
    #[serde(rename = "Path")]
    pub path: ::std::string::String,
    #[doc = "settable"]
    #[serde(deserialize_with = "null_default", rename = "Settable")]
    pub settable: ::std::vec::Vec<::std::string::String>,
}
#[doc = "PluginEnv plugin env"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct PluginEnv {
    #[doc = "description"]
    #[serde(rename = "Description")]
    pub description: ::std::string::String,
    #[doc = "name"]
    #[serde(rename = "Name")]
    pub name: ::std::string::String,
    #[doc = "settable"]
    #[serde(deserialize_with = "null_default", rename = "Settable")]
    pub settable: ::std::vec::Vec<::std::string::String>,
    #[doc = "value"]
    #[serde(rename = "Value")]
    pub value: ::std::string::String,
}
#[doc = "PluginInterfaceType plugin interface type"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct PluginInterfaceType {
    #[doc = "capability"]
    #[serde(rename = "Capability")]
    pub capability: ::std::string::String,
    #[doc = "prefix"]
    #[serde(rename = "Prefix")]
    pub prefix: ::std::string::String,
    #[doc = "version"]
    #[serde(rename = "Version")]
    pub version: ::std::string::String,
}
#[doc = "PluginMount plugin mount"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct PluginMount {
    #[doc = "description"]
    #[serde(rename = "Description")]
    pub description: ::std::string::String,
    #[doc = "destination"]
    #[serde(rename = "Destination")]
    pub destination: ::std::string::String,
    #[doc = "name"]
    #[serde(rename = "Name")]
    pub name: ::std::string::String,
    #[doc = "options"]
    #[serde(deserialize_with = "null_default", rename = "Options")]
    pub options: ::std::vec::Vec<::std::string::String>,
    #[doc = "settable"]
    #[serde(deserialize_with = "null_default", rename = "Settable")]
    pub settable: ::std::vec::Vec<::std::string::String>,
    #[doc = "source"]
    #[serde(rename = "Source")]
    pub source: ::std::string::String,
    #[doc = "type"]
    #[serde(rename = "Type")]
    pub type_: ::std::string::String,
}
#[doc = "`PluginSettings`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct PluginSettings {
    #[doc = "args"]
    #[serde(deserialize_with = "null_default", rename = "Args")]
    pub args: ::std::vec::Vec<::std::string::String>,
    #[doc = "devices"]
    #[serde(deserialize_with = "null_default", rename = "Devices")]
    pub devices: ::std::vec::Vec<PluginDevice>,
    #[doc = "env"]
    #[serde(deserialize_with = "null_default", rename = "Env")]
    pub env: ::std::vec::Vec<::std::string::String>,
    #[doc = "mounts"]
    #[serde(deserialize_with = "null_default", rename = "Mounts")]
    pub mounts: ::std::vec::Vec<PluginMount>,
}
#[doc = "`Plugins`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct Plugins {
    #[doc = "Authorization is provided for compatibility, will always be nil as Podman has no daemon"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub authorization: ::std::vec::Vec<::std::string::String>,
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub log: ::std::vec::Vec<::std::string::String>,
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub network: ::std::vec::Vec<::std::string::String>,
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub volume: ::std::vec::Vec<::std::string::String>,
}
#[doc = "`PodBasicConfig`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct PodBasicConfig {
    #[doc = "ExitPolicy determines the pod's exit and stop behaviour."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub exit_policy: ::std::option::Option<::std::string::String>,
    #[doc = "Hostname is the pod's hostname. If not set, the name of the pod will\nbe used (if a name was not provided here, the name auto-generated for\nthe pod will be used). This will be used by the infra container and\nall containers in the pod as long as the UTS namespace is shared.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub hostname: ::std::option::Option<::std::string::String>,
    #[doc = "InfraCommand sets the command that will be used to start the infra\ncontainer.\nIf not set, the default set in the Libpod configuration file will be\nused.\nConflicts with NoInfra=true.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub infra_command: ::std::vec::Vec<::std::string::String>,
    #[doc = "InfraConmonPidFile is a custom path to store the infra container's\nconmon PID."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub infra_conmon_pid_file: ::std::option::Option<::std::string::String>,
    #[doc = "InfraImage is the image that will be used for the infra container.\nIf not set, the default set in the Libpod configuration file will be\nused.\nConflicts with NoInfra=true.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub infra_image: ::std::option::Option<::std::string::String>,
    #[doc = "InfraName is the name that will be used for the infra container.\nIf not set, the default set in the Libpod configuration file will be\nused.\nConflicts with NoInfra=true.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub infra_name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub ipcns: ::std::option::Option<Namespace>,
    #[doc = "Labels are key-value pairs that are used to add metadata to pods.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub labels: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "Name is the name of the pod.\nIf not provided, a name will be generated when the pod is created.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    #[doc = "NoInfra tells the pod not to create an infra container. If this is\ndone, many networking-related options will become unavailable.\nConflicts with setting any options in PodNetworkConfig, and the\nInfraCommand and InfraImages in this struct.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub no_infra: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub pidns: ::std::option::Option<Namespace>,
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub pod_create_command: ::std::vec::Vec<::std::string::String>,
    #[doc = "Devices contains user specified Devices to be added to the Pod"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub pod_devices: ::std::vec::Vec<::std::string::String>,
    #[doc = "RestartPolicy is the pod's restart policy - an action which\nwill be taken when one or all the containers in the pod exits.\nIf not given, the default policy will be set to Always, which\nrestarts the containers in the pod when they exit indefinitely.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub restart_policy: ::std::option::Option<::std::string::String>,
    #[doc = "RestartRetries is the number of attempts that will be made to restart\nthe container.\nOnly available when RestartPolicy is set to \"on-failure\".\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub restart_tries: ::std::option::Option<i64>,
    #[doc = "PodCreateCommand is the command used to create this pod.\nThis will be shown in the output of Inspect() on the pod, and may\nalso be used by some tools that wish to recreate the pod\n(e.g. `podman generate systemd --new`).\nOptional.\nShareParent determines if all containers in the pod will share the pod's cgroup as the cgroup parent"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub share_parent: ::std::option::Option<bool>,
    #[doc = "SharedNamespaces instructs the pod to share a set of namespaces.\nShared namespaces will be joined (by default) by every container\nwhich joins the pod.\nIf not set and NoInfra is false, the pod will set a default set of\nnamespaces to share.\nConflicts with NoInfra=true.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub shared_namespaces: ::std::vec::Vec<::std::string::String>,
    #[doc = "Sysctl sets kernel parameters for the pod"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub sysctl: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub userns: ::std::option::Option<Namespace>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub utsns: ::std::option::Option<Namespace>,
}
#[doc = "This will be expanded in future updates to pods."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct PodCgroupConfig {
    #[doc = "CgroupParent is the parent for the Cgroup that the pod will create.\nThis pod cgroup will, in turn, be the default cgroup parent for all\ncontainers in the pod.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cgroup_parent: ::std::option::Option<::std::string::String>,
}
#[doc = "The JSON tags below are made to match the respective field in ContainerCreateOptions for the purpose of mapping."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct PodCreateOptions {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cgroup_parent: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub container_command: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub container_conmon_pidfile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub container_name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cpus: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cpuset_cpus: ::std::option::Option<::std::string::String>,
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub create_command: ::std::vec::Vec<::std::string::String>,
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub device_read_bps: ::std::vec::Vec<::std::string::String>,
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub devices: ::std::vec::Vec<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub exit_policy: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub hostname: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub infra: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub infra_image: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub ipc: ::std::option::Option<::std::string::String>,
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub labels: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub net: ::std::option::Option<NetOptions>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub pid: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub restart: ::std::option::Option<::std::string::String>,
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub security_opt: ::std::vec::Vec<::std::string::String>,
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub share: ::std::vec::Vec<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub share_parent: ::std::option::Option<bool>,
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub sysctl: ::std::vec::Vec<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub uts: ::std::option::Option<::std::string::String>,
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub volume: ::std::vec::Vec<::std::string::String>,
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub volumes_from: ::std::vec::Vec<::std::string::String>,
}
#[doc = "`PodKillReport`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct PodKillReport {
    #[serde(
        rename = "Errs",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub errs: ::std::vec::Vec<::std::string::String>,
    #[serde(rename = "Id", skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
}
#[doc = "`PodNetworkConfig`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct PodNetworkConfig {
    #[doc = "CNINetworks is a list of CNI networks to join the container to.\nIf this list is empty, the default CNI network will be joined\ninstead. If at least one entry is present, we will not join the\ndefault network (unless it is part of this list).\nOnly available if NetNS is set to bridge.\nOptional.\nDeprecated: as of podman 4.0 use \"Networks\" instead."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub cni_networks: ::std::vec::Vec<::std::string::String>,
    #[doc = "DNSOption is a set of DNS options that will be used in the infra\ncontainer's resolv.conf, which will, by default, be shared with all\ncontainers in the pod.\nConflicts with NoInfra=true.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub dns_option: ::std::vec::Vec<::std::string::String>,
    #[doc = "DNSSearch is a set of DNS search domains that will be used in the\ninfra container's resolv.conf, which will, by default, be shared with\nall containers in the pod.\nIf not provided, DNS search domains from the host's resolv.conf will\nbe used.\nConflicts with NoInfra=true.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub dns_search: ::std::vec::Vec<::std::string::String>,
    #[doc = "DNSServer is a set of DNS servers that will be used in the infra\ncontainer's resolv.conf, which will, by default, be shared with all\ncontainers in the pod.\nIf not provided, the host's DNS servers will be used, unless the only\nserver set is a localhost address. As the container cannot connect to\nthe host's localhost, a default server will instead be set.\nConflicts with NoInfra=true.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub dns_server: ::std::vec::Vec<::std::string::String>,
    #[doc = "HostAdd is a set of hosts that will be added to the infra container's\netc/hosts that will, by default, be shared with all containers in\nthe pod.\nConflicts with NoInfra=true and NoManageHosts.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub hostadd: ::std::vec::Vec<::std::string::String>,
    #[doc = "HostsFile is the base file to create the `/etc/hosts` file inside the infra container.\nThis must either be an absolute path to a file on the host system, or one of the\nspecial flags `image` or `none`.\nIf it is empty it defaults to the base_hosts_file configuration in containers.conf.\nConflicts with NoInfra=true and NoManageHosts.\nOptional."]
    #[serde(
        rename = "hostsFile",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub hosts_file: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub netns: ::std::option::Option<Namespace>,
    #[doc = "NetworkOptions are additional options for each network\nOptional."]
    #[serde(default, skip_serializing_if = "::std::collections::HashMap::is_empty")]
    pub network_options:
        ::std::collections::HashMap<::std::string::String, ::std::vec::Vec<::std::string::String>>,
    #[doc = "Map of networks names to ids the container should join to.\nYou can request additional settings for each network, you can\nset network aliases, static ips, static mac address  and the\nnetwork interface name for this container on the specific network.\nIf the map is empty and the bridge network mode is set the container\nwill be joined to the default network."]
    #[serde(
        rename = "Networks",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub networks: ::std::collections::HashMap<::std::string::String, PerNetworkOptions>,
    #[doc = "NoManageHostname indicates that /etc/hostname should not be managed\nby the pod. Instead, each container will create a separate\netc/hostname as they would if not in a pod."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub no_manage_hostname: ::std::option::Option<bool>,
    #[doc = "NoManageHosts indicates that /etc/hosts should not be managed by the\npod. Instead, each container will create a separate /etc/hosts as\nthey would if not in a pod.\nConflicts with HostAdd."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub no_manage_hosts: ::std::option::Option<bool>,
    #[doc = "NoManageResolvConf indicates that /etc/resolv.conf should not be\nmanaged by the pod. Instead, each container will create and manage a\nseparate resolv.conf as if they had not joined a pod.\nConflicts with NoInfra=true and DNSServer, DNSSearch, DNSOption.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub no_manage_resolv_conf: ::std::option::Option<bool>,
    #[doc = "PortMappings is a set of ports to map into the infra container.\nAs, by default, containers share their network with the infra\ncontainer, this will forward the ports to the entire pod.\nOnly available if NetNS is set to Bridge, Slirp, or Pasta.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub portmappings: ::std::vec::Vec<PortMapping>,
}
#[doc = "`PodPauseReport`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct PodPauseReport {
    #[serde(
        rename = "Errs",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub errs: ::std::vec::Vec<::std::string::String>,
    #[serde(rename = "Id", skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
}
#[doc = "`PodPruneReport`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct PodPruneReport {
    #[serde(rename = "Err", skip_serializing_if = "::std::option::Option::is_none")]
    pub err: ::std::option::Option<::std::string::String>,
    #[serde(rename = "Id", skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
}
#[doc = "`PodResourceConfig`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct PodResourceConfig {
    #[doc = "CPU period of the cpuset, determined by --cpus"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cpu_period: ::std::option::Option<i64>,
    #[doc = "CPU quota of the cpuset, determined by --cpus"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cpu_quota: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub resource_limits: ::std::option::Option<LinuxResources>,
    #[doc = "ThrottleReadBpsDevice contains the rate at which the devices in the pod can be read from/accessed"]
    #[serde(
        rename = "throttleReadBpsDevice",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub throttle_read_bps_device:
        ::std::collections::HashMap<::std::string::String, LinuxThrottleDevice>,
}
#[doc = "`PodRestartReport`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct PodRestartReport {
    #[serde(
        rename = "Errs",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub errs: ::std::vec::Vec<::std::string::String>,
    #[serde(rename = "Id", skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
}
#[doc = "`PodRmReport`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct PodRmReport {
    #[serde(rename = "Err", skip_serializing_if = "::std::option::Option::is_none")]
    pub err: ::std::option::Option<::std::string::String>,
    #[serde(rename = "Id", skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "RemovedCtrs",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub removed_ctrs: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
}
#[doc = "`PodSecurityConfig`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct PodSecurityConfig {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub idmappings: ::std::option::Option<IdMappingOptions>,
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub security_opt: ::std::vec::Vec<::std::string::String>,
}
#[doc = "PodSpecGenerator describes options to create a pod"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct PodSpecGenerator {
    #[doc = "CgroupParent is the parent for the Cgroup that the pod will create.\nThis pod cgroup will, in turn, be the default cgroup parent for all\ncontainers in the pod.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cgroup_parent: ::std::option::Option<::std::string::String>,
    #[doc = "CNINetworks is a list of CNI networks to join the container to.\nIf this list is empty, the default CNI network will be joined\ninstead. If at least one entry is present, we will not join the\ndefault network (unless it is part of this list).\nOnly available if NetNS is set to bridge.\nOptional.\nDeprecated: as of podman 4.0 use \"Networks\" instead."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub cni_networks: ::std::vec::Vec<::std::string::String>,
    #[doc = "CPU period of the cpuset, determined by --cpus"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cpu_period: ::std::option::Option<i64>,
    #[doc = "CPU quota of the cpuset, determined by --cpus"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cpu_quota: ::std::option::Option<i64>,
    #[doc = "DNSOption is a set of DNS options that will be used in the infra\ncontainer's resolv.conf, which will, by default, be shared with all\ncontainers in the pod.\nConflicts with NoInfra=true.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub dns_option: ::std::vec::Vec<::std::string::String>,
    #[doc = "DNSSearch is a set of DNS search domains that will be used in the\ninfra container's resolv.conf, which will, by default, be shared with\nall containers in the pod.\nIf not provided, DNS search domains from the host's resolv.conf will\nbe used.\nConflicts with NoInfra=true.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub dns_search: ::std::vec::Vec<::std::string::String>,
    #[doc = "DNSServer is a set of DNS servers that will be used in the infra\ncontainer's resolv.conf, which will, by default, be shared with all\ncontainers in the pod.\nIf not provided, the host's DNS servers will be used, unless the only\nserver set is a localhost address. As the container cannot connect to\nthe host's localhost, a default server will instead be set.\nConflicts with NoInfra=true.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub dns_server: ::std::vec::Vec<::std::string::String>,
    #[doc = "ExitPolicy determines the pod's exit and stop behaviour."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub exit_policy: ::std::option::Option<::std::string::String>,
    #[doc = "HostAdd is a set of hosts that will be added to the infra container's\netc/hosts that will, by default, be shared with all containers in\nthe pod.\nConflicts with NoInfra=true and NoManageHosts.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub hostadd: ::std::vec::Vec<::std::string::String>,
    #[doc = "Hostname is the pod's hostname. If not set, the name of the pod will\nbe used (if a name was not provided here, the name auto-generated for\nthe pod will be used). This will be used by the infra container and\nall containers in the pod as long as the UTS namespace is shared.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub hostname: ::std::option::Option<::std::string::String>,
    #[doc = "HostsFile is the base file to create the `/etc/hosts` file inside the infra container.\nThis must either be an absolute path to a file on the host system, or one of the\nspecial flags `image` or `none`.\nIf it is empty it defaults to the base_hosts_file configuration in containers.conf.\nConflicts with NoInfra=true and NoManageHosts.\nOptional."]
    #[serde(
        rename = "hostsFile",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub hosts_file: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub idmappings: ::std::option::Option<IdMappingOptions>,
    #[doc = "Image volumes bind-mount a container-image mount into the pod's infra container.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub image_volumes: ::std::vec::Vec<ImageVolume>,
    #[doc = "InfraCommand sets the command that will be used to start the infra\ncontainer.\nIf not set, the default set in the Libpod configuration file will be\nused.\nConflicts with NoInfra=true.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub infra_command: ::std::vec::Vec<::std::string::String>,
    #[doc = "InfraConmonPidFile is a custom path to store the infra container's\nconmon PID."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub infra_conmon_pid_file: ::std::option::Option<::std::string::String>,
    #[doc = "InfraImage is the image that will be used for the infra container.\nIf not set, the default set in the Libpod configuration file will be\nused.\nConflicts with NoInfra=true.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub infra_image: ::std::option::Option<::std::string::String>,
    #[doc = "InfraName is the name that will be used for the infra container.\nIf not set, the default set in the Libpod configuration file will be\nused.\nConflicts with NoInfra=true.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub infra_name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub ipcns: ::std::option::Option<Namespace>,
    #[doc = "Labels are key-value pairs that are used to add metadata to pods.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub labels: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "Mounts are mounts that will be added to the pod.\nThese will supersede Image Volumes and VolumesFrom volumes where\nthere are conflicts.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub mounts: ::std::vec::Vec<Mount>,
    #[doc = "Name is the name of the pod.\nIf not provided, a name will be generated when the pod is created.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub netns: ::std::option::Option<Namespace>,
    #[doc = "NetworkOptions are additional options for each network\nOptional."]
    #[serde(default, skip_serializing_if = "::std::collections::HashMap::is_empty")]
    pub network_options:
        ::std::collections::HashMap<::std::string::String, ::std::vec::Vec<::std::string::String>>,
    #[doc = "Map of networks names to ids the container should join to.\nYou can request additional settings for each network, you can\nset network aliases, static ips, static mac address  and the\nnetwork interface name for this container on the specific network.\nIf the map is empty and the bridge network mode is set the container\nwill be joined to the default network."]
    #[serde(
        rename = "Networks",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub networks: ::std::collections::HashMap<::std::string::String, PerNetworkOptions>,
    #[doc = "NoInfra tells the pod not to create an infra container. If this is\ndone, many networking-related options will become unavailable.\nConflicts with setting any options in PodNetworkConfig, and the\nInfraCommand and InfraImages in this struct.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub no_infra: ::std::option::Option<bool>,
    #[doc = "NoManageHostname indicates that /etc/hostname should not be managed\nby the pod. Instead, each container will create a separate\netc/hostname as they would if not in a pod."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub no_manage_hostname: ::std::option::Option<bool>,
    #[doc = "NoManageHosts indicates that /etc/hosts should not be managed by the\npod. Instead, each container will create a separate /etc/hosts as\nthey would if not in a pod.\nConflicts with HostAdd."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub no_manage_hosts: ::std::option::Option<bool>,
    #[doc = "NoManageResolvConf indicates that /etc/resolv.conf should not be\nmanaged by the pod. Instead, each container will create and manage a\nseparate resolv.conf as if they had not joined a pod.\nConflicts with NoInfra=true and DNSServer, DNSSearch, DNSOption.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub no_manage_resolv_conf: ::std::option::Option<bool>,
    #[doc = "Overlay volumes are named volumes that will be added to the pod.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub overlay_volumes: ::std::vec::Vec<OverlayVolume>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub pidns: ::std::option::Option<Namespace>,
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub pod_create_command: ::std::vec::Vec<::std::string::String>,
    #[doc = "Devices contains user specified Devices to be added to the Pod"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub pod_devices: ::std::vec::Vec<::std::string::String>,
    #[doc = "PortMappings is a set of ports to map into the infra container.\nAs, by default, containers share their network with the infra\ncontainer, this will forward the ports to the entire pod.\nOnly available if NetNS is set to Bridge, Slirp, or Pasta.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub portmappings: ::std::vec::Vec<PortMapping>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub resource_limits: ::std::option::Option<LinuxResources>,
    #[doc = "RestartPolicy is the pod's restart policy - an action which\nwill be taken when one or all the containers in the pod exits.\nIf not given, the default policy will be set to Always, which\nrestarts the containers in the pod when they exit indefinitely.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub restart_policy: ::std::option::Option<::std::string::String>,
    #[doc = "RestartRetries is the number of attempts that will be made to restart\nthe container.\nOnly available when RestartPolicy is set to \"on-failure\".\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub restart_tries: ::std::option::Option<i64>,
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub security_opt: ::std::vec::Vec<::std::string::String>,
    #[doc = "The ID of the pod's service container."]
    #[serde(
        rename = "serviceContainerID",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub service_container_id: ::std::option::Option<::std::string::String>,
    #[doc = "PodCreateCommand is the command used to create this pod.\nThis will be shown in the output of Inspect() on the pod, and may\nalso be used by some tools that wish to recreate the pod\n(e.g. `podman generate systemd --new`).\nOptional.\nShareParent determines if all containers in the pod will share the pod's cgroup as the cgroup parent"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub share_parent: ::std::option::Option<bool>,
    #[doc = "SharedNamespaces instructs the pod to share a set of namespaces.\nShared namespaces will be joined (by default) by every container\nwhich joins the pod.\nIf not set and NoInfra is false, the pod will set a default set of\nnamespaces to share.\nConflicts with NoInfra=true.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub shared_namespaces: ::std::vec::Vec<::std::string::String>,
    #[doc = "ShmSize is the size of the tmpfs to mount in at /dev/shm, in bytes.\nConflicts with ShmSize if IpcNS is not private.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shm_size: ::std::option::Option<i64>,
    #[doc = "ShmSizeSystemd is the size of systemd-specific tmpfs mounts\nspecifically /run, /run/lock, /var/log/journal and /tmp.\nOptional"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shm_size_systemd: ::std::option::Option<i64>,
    #[doc = "Sysctl sets kernel parameters for the pod"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub sysctl: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "ThrottleReadBpsDevice contains the rate at which the devices in the pod can be read from/accessed"]
    #[serde(
        rename = "throttleReadBpsDevice",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub throttle_read_bps_device:
        ::std::collections::HashMap<::std::string::String, LinuxThrottleDevice>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub userns: ::std::option::Option<Namespace>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub utsns: ::std::option::Option<Namespace>,
    #[doc = "Volumes are named volumes that will be added to the pod.\nThese will supersede Image Volumes and VolumesFrom  volumes where\nthere are conflicts.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub volumes: ::std::vec::Vec<NamedVolume>,
    #[doc = "VolumesFrom is a set of containers whose volumes will be added to\nthis pod. The name or ID of the container must be provided, and\nmay optionally be followed by a : and then one or more\ncomma-separated options. Valid options are 'ro', 'rw', and 'z'.\nOptions will be used for all volumes sourced from the container."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub volumes_from: ::std::vec::Vec<::std::string::String>,
}
#[doc = "`PodStartReport`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct PodStartReport {
    #[serde(
        rename = "Errs",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub errs: ::std::vec::Vec<::std::string::String>,
    #[serde(rename = "Id", skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "RawInput",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub raw_input: ::std::option::Option<::std::string::String>,
}
#[doc = "`PodStatsReport`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct PodStatsReport {
    #[doc = "Humanized disk usage read + write"]
    #[serde(
        rename = "BlockIO",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub block_io: ::std::option::Option<::std::string::String>,
    #[doc = "Container ID"]
    #[serde(rename = "CID", skip_serializing_if = "::std::option::Option::is_none")]
    pub cid: ::std::option::Option<::std::string::String>,
    #[doc = "Percentage of CPU utilized by pod"]
    #[serde(rename = "CPU", skip_serializing_if = "::std::option::Option::is_none")]
    pub cpu: ::std::option::Option<::std::string::String>,
    #[doc = "Percentage of Memory utilized by pod"]
    #[serde(rename = "Mem", skip_serializing_if = "::std::option::Option::is_none")]
    pub mem: ::std::option::Option<::std::string::String>,
    #[doc = "Humanized Memory usage and maximum"]
    #[serde(
        rename = "MemUsage",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub mem_usage: ::std::option::Option<::std::string::String>,
    #[doc = "Memory usage and maximum in bytes"]
    #[serde(
        rename = "MemUsageBytes",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub mem_usage_bytes: ::std::option::Option<::std::string::String>,
    #[doc = "Pod Name"]
    #[serde(
        rename = "Name",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
    #[doc = "Network usage inbound + outbound"]
    #[serde(
        rename = "NetIO",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub net_io: ::std::option::Option<::std::string::String>,
    #[doc = "Container PID"]
    #[serde(
        rename = "PIDS",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub pids: ::std::option::Option<::std::string::String>,
    #[doc = "Pod ID"]
    #[serde(rename = "Pod", skip_serializing_if = "::std::option::Option::is_none")]
    pub pod: ::std::option::Option<::std::string::String>,
}
#[doc = "`PodStopReport`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct PodStopReport {
    #[serde(
        rename = "Errs",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub errs: ::std::vec::Vec<::std::string::String>,
    #[serde(rename = "Id", skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "RawInput",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub raw_input: ::std::option::Option<::std::string::String>,
}
#[doc = "`PodStorageConfig`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct PodStorageConfig {
    #[doc = "Image volumes bind-mount a container-image mount into the pod's infra container.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub image_volumes: ::std::vec::Vec<ImageVolume>,
    #[doc = "Mounts are mounts that will be added to the pod.\nThese will supersede Image Volumes and VolumesFrom volumes where\nthere are conflicts.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub mounts: ::std::vec::Vec<Mount>,
    #[doc = "Overlay volumes are named volumes that will be added to the pod.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub overlay_volumes: ::std::vec::Vec<OverlayVolume>,
    #[doc = "ShmSize is the size of the tmpfs to mount in at /dev/shm, in bytes.\nConflicts with ShmSize if IpcNS is not private.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shm_size: ::std::option::Option<i64>,
    #[doc = "ShmSizeSystemd is the size of systemd-specific tmpfs mounts\nspecifically /run, /run/lock, /var/log/journal and /tmp.\nOptional"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shm_size_systemd: ::std::option::Option<i64>,
    #[doc = "Volumes are named volumes that will be added to the pod.\nThese will supersede Image Volumes and VolumesFrom  volumes where\nthere are conflicts.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub volumes: ::std::vec::Vec<NamedVolume>,
    #[doc = "VolumesFrom is a set of containers whose volumes will be added to\nthis pod. The name or ID of the container must be provided, and\nmay optionally be followed by a : and then one or more\ncomma-separated options. Valid options are 'ro', 'rw', and 'z'.\nOptions will be used for all volumes sourced from the container."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub volumes_from: ::std::vec::Vec<::std::string::String>,
}
#[doc = "`PodTopOkBody`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct PodTopOkBody {
    #[doc = "Each process running in the container, where each is process\nis an array of values corresponding to the titles."]
    #[serde(deserialize_with = "null_default", rename = "Processes")]
    pub processes: ::std::vec::Vec<::std::vec::Vec<::std::string::String>>,
    #[doc = "The ps column titles"]
    #[serde(deserialize_with = "null_default", rename = "Titles")]
    pub titles: ::std::vec::Vec<::std::string::String>,
}
#[doc = "`PodUnpauseReport`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct PodUnpauseReport {
    #[serde(
        rename = "Errs",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub errs: ::std::vec::Vec<::std::string::String>,
    #[serde(rename = "Id", skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
}
#[doc = "Port An open port on a container"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct Port {
    #[doc = "Host IP address that the container's port is mapped to"]
    #[serde(rename = "IP", skip_serializing_if = "::std::option::Option::is_none")]
    pub ip: ::std::option::Option<::std::string::String>,
    #[doc = "Port on the container"]
    #[serde(rename = "PrivatePort")]
    pub private_port: i64,
    #[doc = "Port exposed on the host"]
    #[serde(
        rename = "PublicPort",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub public_port: ::std::option::Option<i64>,
    #[doc = "type"]
    #[serde(rename = "Type")]
    pub type_: ::std::string::String,
}
#[doc = "PortBinding represents a binding between a Host IP address and a Host Port"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct PortBinding {
    #[doc = "HostIP is the host IP Address"]
    #[serde(
        rename = "HostIp",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub host_ip: ::std::option::Option<::std::string::String>,
    #[doc = "HostPort is the host port number"]
    #[serde(
        rename = "HostPort",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub host_port: ::std::option::Option<::std::string::String>,
}
#[doc = "PortMap is a collection of PortBinding indexed by Port"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct PortMap(
    pub ::std::collections::HashMap<::std::string::String, ::std::vec::Vec<PortBinding>>,
);
impl ::std::ops::Deref for PortMap {
    type Target = ::std::collections::HashMap<::std::string::String, ::std::vec::Vec<PortBinding>>;
    fn deref(
        &self,
    ) -> &::std::collections::HashMap<::std::string::String, ::std::vec::Vec<PortBinding>> {
        &self.0
    }
}
impl ::std::convert::From<PortMap>
    for ::std::collections::HashMap<::std::string::String, ::std::vec::Vec<PortBinding>>
{
    fn from(value: PortMap) -> Self {
        value.0
    }
}
impl
    ::std::convert::From<
        ::std::collections::HashMap<::std::string::String, ::std::vec::Vec<PortBinding>>,
    > for PortMap
{
    fn from(
        value: ::std::collections::HashMap<::std::string::String, ::std::vec::Vec<PortBinding>>,
    ) -> Self {
        Self(value)
    }
}
#[doc = "`PortMapping`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct PortMapping {
    #[doc = "ContainerPort is the port number that will be exposed from the\ncontainer.\nMandatory."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub container_port: ::std::option::Option<i64>,
    #[doc = "HostIP is the IP that we will bind to on the host.\nIf unset, assumed to be 0.0.0.0 (all interfaces)."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub host_ip: ::std::option::Option<::std::string::String>,
    #[doc = "HostPort is the port number that will be forwarded from the host into\nthe container.\nIf omitted, a random port on the host (guaranteed to be over 1024)\nwill be assigned."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub host_port: ::std::option::Option<i64>,
    #[doc = "Protocol is the protocol forward.\nMust be either \"tcp\", \"udp\", and \"sctp\", or some combination of these\nseparated by commas.\nIf unset, assumed to be TCP."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub protocol: ::std::option::Option<::std::string::String>,
    #[doc = "Range is the number of ports that will be forwarded, starting at\nHostPort and ContainerPort and counting up.\nThis is 1-indexed, so 1 is assumed to be a single port (only the\nHostport:Containerport mapping will be added), 2 is two ports (both\nHostport:Containerport and Hostport+1:Containerport+1), etc.\nIf unset, assumed to be 1 (a single port).\nBoth hostport + range and containerport + range must be less than\n65536."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub range: ::std::option::Option<i64>,
}
#[doc = "PortSet is a collection of structs indexed by Port"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct PortSet(
    pub  ::std::collections::HashMap<
        ::std::string::String,
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
);
impl ::std::ops::Deref for PortSet {
    type Target = ::std::collections::HashMap<
        ::std::string::String,
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >;
    fn deref(
        &self,
    ) -> &::std::collections::HashMap<
        ::std::string::String,
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    > {
        &self.0
    }
}
impl ::std::convert::From<PortSet>
    for ::std::collections::HashMap<
        ::std::string::String,
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >
{
    fn from(value: PortSet) -> Self {
        value.0
    }
}
impl
    ::std::convert::From<
        ::std::collections::HashMap<
            ::std::string::String,
            ::serde_json::Map<::std::string::String, ::serde_json::Value>,
        >,
    > for PortSet
{
    fn from(
        value: ::std::collections::HashMap<
            ::std::string::String,
            ::serde_json::Map<::std::string::String, ::serde_json::Value>,
        >,
    ) -> Self {
        Self(value)
    }
}
#[doc = "POSIXRlimit type and restrictions"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct PosixRlimit {
    #[doc = "Hard is the hard limit for the specified type"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub hard: ::std::option::Option<i64>,
    #[doc = "Soft is the soft limit for the specified type"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub soft: ::std::option::Option<i64>,
    #[doc = "Type of the rlimit to set"]
    #[serde(
        rename = "type",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub type_: ::std::option::Option<::std::string::String>,
}
#[doc = "`Propagation`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
#[serde(transparent)]
pub struct Propagation(pub ::std::string::String);
impl ::std::ops::Deref for Propagation {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Propagation> for ::std::string::String {
    fn from(value: Propagation) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Propagation {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::std::fmt::Display for Propagation {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
impl ::std::str::FromStr for Propagation {
    type Err = ::std::convert::Infallible;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.to_string()))
    }
}
#[doc = "POST \"/volumes/prune\""]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct PruneReport {
    #[serde(rename = "Err", skip_serializing_if = "::std::option::Option::is_none")]
    pub err: ::std::option::Option<::std::string::String>,
    #[serde(rename = "Id", skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Size",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub size: ::std::option::Option<i64>,
}
#[doc = "PublishState represents the state of a Volume as it pertains to its\nuse on a particular Node."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
#[serde(transparent)]
pub struct PublishState(pub ::std::string::String);
impl ::std::ops::Deref for PublishState {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<PublishState> for ::std::string::String {
    fn from(value: PublishState) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for PublishState {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::std::fmt::Display for PublishState {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
impl ::std::str::FromStr for PublishState {
    type Err = ::std::convert::Infallible;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.to_string()))
    }
}
#[doc = "PublishStatus represents the status of the volume as published to an\nindividual node"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct PublishStatus {
    #[doc = "NodeID is the ID of the swarm node this Volume is published to."]
    #[serde(
        rename = "NodeID",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub node_id: ::std::option::Option<::std::string::String>,
    #[doc = "PublishContext is the PublishContext returned by the CSI plugin when\na volume is published."]
    #[serde(
        rename = "PublishContext",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub publish_context: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(
        rename = "State",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub state: ::std::option::Option<PublishState>,
}
#[doc = "RemoteSocket describes information about the API socket"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct RemoteSocket {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub exists: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub path: ::std::option::Option<::std::string::String>,
}
#[doc = "Resources contains container's resources (cgroups config, ulimits...)"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct Resources {
    #[serde(
        rename = "BlkioDeviceReadBps",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub blkio_device_read_bps: ::std::vec::Vec<ThrottleDevice>,
    #[serde(
        rename = "BlkioDeviceReadIOps",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub blkio_device_read_i_ops: ::std::vec::Vec<ThrottleDevice>,
    #[serde(
        rename = "BlkioDeviceWriteBps",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub blkio_device_write_bps: ::std::vec::Vec<ThrottleDevice>,
    #[serde(
        rename = "BlkioDeviceWriteIOps",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub blkio_device_write_i_ops: ::std::vec::Vec<ThrottleDevice>,
    #[serde(
        rename = "BlkioWeight",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub blkio_weight: ::std::option::Option<i64>,
    #[serde(
        rename = "BlkioWeightDevice",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub blkio_weight_device: ::std::vec::Vec<WeightDevice>,
    #[doc = "Applicable to UNIX platforms"]
    #[serde(
        rename = "CgroupParent",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cgroup_parent: ::std::option::Option<::std::string::String>,
    #[doc = "Applicable to Windows"]
    #[serde(
        rename = "CpuCount",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpu_count: ::std::option::Option<i64>,
    #[serde(
        rename = "CpuPercent",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpu_percent: ::std::option::Option<i64>,
    #[serde(
        rename = "CpuPeriod",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpu_period: ::std::option::Option<i64>,
    #[serde(
        rename = "CpuQuota",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpu_quota: ::std::option::Option<i64>,
    #[serde(
        rename = "CpuRealtimePeriod",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpu_realtime_period: ::std::option::Option<i64>,
    #[serde(
        rename = "CpuRealtimeRuntime",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpu_realtime_runtime: ::std::option::Option<i64>,
    #[doc = "Applicable to all platforms"]
    #[serde(
        rename = "CpuShares",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpu_shares: ::std::option::Option<i64>,
    #[serde(
        rename = "CpusetCpus",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpuset_cpus: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "CpusetMems",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpuset_mems: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "DeviceCgroupRules",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub device_cgroup_rules: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "DeviceRequests",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub device_requests: ::std::vec::Vec<DeviceRequest>,
    #[serde(
        rename = "Devices",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub devices: ::std::vec::Vec<DeviceMapping>,
    #[serde(
        rename = "IOMaximumBandwidth",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub io_maximum_bandwidth: ::std::option::Option<i64>,
    #[serde(
        rename = "IOMaximumIOps",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub io_maximum_i_ops: ::std::option::Option<i64>,
    #[doc = "KernelMemory specifies the kernel memory limit (in bytes) for the container.\nDeprecated: kernel 5.4 deprecated kmem.limit_in_bytes."]
    #[serde(
        rename = "KernelMemory",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub kernel_memory: ::std::option::Option<i64>,
    #[serde(
        rename = "KernelMemoryTCP",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub kernel_memory_tcp: ::std::option::Option<i64>,
    #[serde(
        rename = "Memory",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub memory: ::std::option::Option<i64>,
    #[serde(
        rename = "MemoryReservation",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub memory_reservation: ::std::option::Option<i64>,
    #[serde(
        rename = "MemorySwap",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub memory_swap: ::std::option::Option<i64>,
    #[serde(
        rename = "MemorySwappiness",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub memory_swappiness: ::std::option::Option<i64>,
    #[serde(
        rename = "NanoCpus",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub nano_cpus: ::std::option::Option<i64>,
    #[serde(
        rename = "OomKillDisable",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub oom_kill_disable: ::std::option::Option<bool>,
    #[serde(
        rename = "PidsLimit",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub pids_limit: ::std::option::Option<i64>,
    #[serde(
        rename = "Ulimits",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub ulimits: ::std::vec::Vec<Ulimit>,
}
#[doc = "`RestartPolicy`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct RestartPolicy {
    #[serde(
        rename = "MaximumRetryCount",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub maximum_retry_count: ::std::option::Option<i64>,
    #[serde(
        rename = "Name",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<RestartPolicyMode>,
}
#[doc = "`RestartPolicyMode`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
#[serde(transparent)]
pub struct RestartPolicyMode(pub ::std::string::String);
impl ::std::ops::Deref for RestartPolicyMode {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<RestartPolicyMode> for ::std::string::String {
    fn from(value: RestartPolicyMode) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for RestartPolicyMode {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::std::fmt::Display for RestartPolicyMode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
impl ::std::str::FromStr for RestartPolicyMode {
    type Err = ::std::convert::Infallible;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.to_string()))
    }
}
#[doc = "`RootFs`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct RootFs {
    #[serde(
        rename = "Layers",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub layers: ::std::vec::Vec<Digest>,
    #[serde(
        rename = "Type",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub type_: ::std::option::Option<::std::string::String>,
}
#[doc = "`Route`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct Route {
    #[doc = "Destination for this route in CIDR form."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub destination: ::std::option::Option<::std::string::String>,
    #[doc = "Gateway IP for this route."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub gateway: ::std::option::Option<::std::string::String>,
    #[doc = "Metric for this route. Optional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub metric: ::std::option::Option<i64>,
}
#[doc = "Schema2HealthConfig is a HealthConfig, which holds configuration settings\nfor the HEALTHCHECK feature, from docker/docker/api/types/container."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct Schema2HealthConfig {
    #[serde(
        rename = "Interval",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub interval: ::std::option::Option<Duration>,
    #[doc = "Retries is the number of consecutive failures needed to consider a container as unhealthy.\nZero means inherit."]
    #[serde(
        rename = "Retries",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub retries: ::std::option::Option<i64>,
    #[serde(
        rename = "StartInterval",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub start_interval: ::std::option::Option<Duration>,
    #[serde(
        rename = "StartPeriod",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub start_period: ::std::option::Option<Duration>,
    #[doc = "Test is the test to perform to check that the container is healthy.\nAn empty slice means to inherit the default.\nThe options are:\n{} : inherit healthcheck\n{\"NONE\"} : disable healthcheck\n{\"CMD\", args...} : exec arguments directly\n{\"CMD-SHELL\", command} : run command with system's default shell"]
    #[serde(
        rename = "Test",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub test: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "Timeout",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub timeout: ::std::option::Option<Duration>,
}
#[doc = "This is publicly visible as c/image/manifest.Schema2List.\nInternal users should usually use Schema2List instead."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct Schema2ListPublic {
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub manifests: ::std::vec::Vec<Schema2ManifestDescriptor>,
    #[serde(
        rename = "mediaType",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub media_type: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "schemaVersion",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub schema_version: ::std::option::Option<i64>,
}
#[doc = "This is publicly visible as c/image/manifest.Schema2ManifestDescriptor."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct Schema2ManifestDescriptor {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub digest: ::std::option::Option<Digest>,
    #[serde(
        rename = "mediaType",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub media_type: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub platform: ::std::option::Option<Schema2PlatformSpec>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub size: ::std::option::Option<i64>,
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub urls: ::std::vec::Vec<::std::string::String>,
}
#[doc = "Schema2PlatformSpec describes the platform which a particular manifest is\nspecialized for.\nThis is publicly visible as c/image/manifest.Schema2PlatformSpec."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct Schema2PlatformSpec {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub architecture: ::std::option::Option<::std::string::String>,
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub features: ::std::vec::Vec<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub os: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "os.features",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub os_features: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "os.version",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub os_version: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub variant: ::std::option::Option<::std::string::String>,
}
#[doc = "Scope defines the Scope of a Cluster Volume. This is how many nodes a\nVolume can be accessed simultaneously on."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
#[serde(transparent)]
pub struct Scope(pub ::std::string::String);
impl ::std::ops::Deref for Scope {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Scope> for ::std::string::String {
    fn from(value: Scope) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Scope {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::std::fmt::Display for Scope {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
impl ::std::str::FromStr for Scope {
    type Err = ::std::convert::Infallible;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.to_string()))
    }
}
#[doc = "`ScpReport`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ScpReport {
    #[serde(rename = "Id", skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
}
#[doc = "Secret represents a Swarm Secret value that must be passed to the CSI\nstorage plugin when operating on this Volume. It represents one key-value\npair of possibly many."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct Secret {
    #[doc = "Key is the name of the key of the key-value pair passed to the plugin."]
    #[serde(rename = "Key", skip_serializing_if = "::std::option::Option::is_none")]
    pub key: ::std::option::Option<::std::string::String>,
    #[doc = "Secret is the swarm Secret object from which to read data. This can be a\nSecret name or ID. The Secret data is retrieved by Swarm and used as the\nvalue of the key-value pair passed to the plugin."]
    #[serde(
        rename = "Secret",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub secret: ::std::option::Option<::std::string::String>,
}
#[doc = "`SecretCreate`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct SecretCreate {
    #[doc = "Base64-url-safe-encoded (RFC 4648) data to store as secret."]
    #[serde(
        rename = "Data",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub data: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Driver",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub driver: ::std::option::Option<SecretDriverSpec>,
    #[doc = "Labels are labels on the secret"]
    #[serde(
        rename = "Labels",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub labels: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "User-defined name of the secret."]
    #[serde(
        rename = "Name",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
}
#[doc = "`SecretCreateReport`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct SecretCreateReport {
    #[serde(rename = "ID", skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
}
#[doc = "`SecretDriverSpec`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct SecretDriverSpec {
    #[serde(
        rename = "Name",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Options",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub options: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
}
#[doc = "`SecretInfoReport`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct SecretInfoReport {
    #[serde(
        rename = "CreatedAt",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub created_at: ::std::option::Option<::std::string::String>,
    #[serde(rename = "ID", skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "SecretData",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub secret_data: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Spec",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub spec: ::std::option::Option<SecretSpec>,
    #[serde(
        rename = "UpdatedAt",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub updated_at: ::std::option::Option<::std::string::String>,
}
#[doc = "`SecretInfoReportCompat`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct SecretInfoReportCompat {
    #[serde(
        rename = "CreatedAt",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub created_at: ::std::option::Option<::std::string::String>,
    #[serde(rename = "ID", skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "SecretData",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub secret_data: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Spec",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub spec: ::std::option::Option<SecretSpec>,
    #[serde(
        rename = "UpdatedAt",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub updated_at: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Version",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub version: ::std::option::Option<SecretVersion>,
}
#[doc = "`SecretRmReport`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct SecretRmReport {
    #[serde(rename = "Err", skip_serializing_if = "::std::option::Option::is_none")]
    pub err: ::std::option::Option<::std::string::String>,
    #[serde(rename = "ID", skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
}
#[doc = "`SecretSpec`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct SecretSpec {
    #[serde(
        rename = "Driver",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub driver: ::std::option::Option<SecretDriverSpec>,
    #[serde(
        rename = "Labels",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub labels: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(
        rename = "Name",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
}
#[doc = "`SecretVersion`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct SecretVersion {
    #[serde(
        rename = "Index",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub index: ::std::option::Option<i64>,
}
#[doc = "SecurityInfo describes the libpod host"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct SecurityInfo {
    #[serde(
        rename = "apparmorEnabled",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub apparmor_enabled: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub capabilities: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub rootless: ::std::option::Option<bool>,
    #[serde(
        rename = "seccompEnabled",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub seccomp_enabled: ::std::option::Option<bool>,
    #[serde(
        rename = "seccompProfilePath",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub seccomp_profile_path: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "selinuxEnabled",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub selinux_enabled: ::std::option::Option<bool>,
}
#[doc = "ServiceCreateResponse contains the information returned to a client on the\ncreation of a new service."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ServiceCreateResponse {
    #[doc = "The ID of the created service."]
    #[serde(rename = "ID", skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[doc = "Optional warning message.\n\nFIXME(thaJeztah): this should have \"omitempty\" in the generated type."]
    #[serde(
        rename = "Warnings",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub warnings: ::std::vec::Vec<::std::string::String>,
}
#[doc = "ServiceInfo represents service parameters with the list of service's tasks"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ServiceInfo {
    #[serde(
        rename = "LocalLBIndex",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub local_lb_index: ::std::option::Option<i64>,
    #[serde(
        rename = "Ports",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub ports: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "Tasks",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub tasks: ::std::vec::Vec<Task>,
    #[serde(rename = "VIP", skip_serializing_if = "::std::option::Option::is_none")]
    pub vip: ::std::option::Option<::std::string::String>,
}
#[doc = "ServiceUpdateResponse service update response"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ServiceUpdateResponse {
    #[doc = "Optional warning messages"]
    #[serde(
        rename = "Warnings",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub warnings: ::std::vec::Vec<::std::string::String>,
}
#[doc = "SharingMode defines the Sharing of a Cluster Volume. This is how Tasks using a\nVolume at the same time can use it."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
#[serde(transparent)]
pub struct SharingMode(pub ::std::string::String);
impl ::std::ops::Deref for SharingMode {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<SharingMode> for ::std::string::String {
    fn from(value: SharingMode) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for SharingMode {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::std::fmt::Display for SharingMode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
impl ::std::str::FromStr for SharingMode {
    type Err = ::std::convert::Infallible;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.to_string()))
    }
}
#[doc = "It implements the [os.Signal] interface."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Signal(pub i64);
impl ::std::ops::Deref for Signal {
    type Target = i64;
    fn deref(&self) -> &i64 {
        &self.0
    }
}
impl ::std::convert::From<Signal> for i64 {
    fn from(value: Signal) -> Self {
        value.0
    }
}
impl ::std::convert::From<i64> for Signal {
    fn from(value: i64) -> Self {
        Self(value)
    }
}
impl ::std::fmt::Display for Signal {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
impl ::std::str::FromStr for Signal {
    type Err = <i64 as ::std::str::FromStr>::Err;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.parse()?))
    }
}
#[doc = "SlirpInfo describes the slirp executable that is being used"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct SlirpInfo {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub executable: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub package: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub version: ::std::option::Option<::std::string::String>,
}
#[doc = "SpecGenerator creates an OCI spec and Libpod configuration options to create\na container based on the given configuration."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct SpecGenerator {
    #[doc = "Annotations are key-value options passed into the container runtime\nthat can be used to trigger special behavior.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub annotations: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "ApparmorProfile is the name of the Apparmor profile the container\nwill use.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub apparmor_profile: ::std::option::Option<::std::string::String>,
    #[doc = "BaseHostsFile is the base file to create the `/etc/hosts` file inside the container.\nThis must either be an absolute path to a file on the host system, or one of the\nspecial flags `image` or `none`.\nIf it is empty it defaults to the base_hosts_file configuration in containers.conf.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub base_hosts_file: ::std::option::Option<::std::string::String>,
    #[doc = "CapAdd are capabilities which will be added to the container.\nConflicts with Privileged.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub cap_add: ::std::vec::Vec<::std::string::String>,
    #[doc = "CapDrop are capabilities which will be removed from the container.\nConflicts with Privileged.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub cap_drop: ::std::vec::Vec<::std::string::String>,
    #[doc = "CgroupParent is the container's Cgroup parent.\nIf not set, the default for the current cgroup driver will be used.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cgroup_parent: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cgroupns: ::std::option::Option<Namespace>,
    #[doc = "CgroupsMode sets a policy for how cgroups will be created for the\ncontainer, including the ability to disable creation entirely.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cgroups_mode: ::std::option::Option<::std::string::String>,
    #[doc = "ChrootDirs is an additional set of directories that need to be\ntreated as root directories. Standard bind mounts will be mounted\ninto paths relative to these directories.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub chroot_directories: ::std::vec::Vec<::std::string::String>,
    #[doc = "CNINetworks is a list of CNI networks to join the container to.\nIf this list is empty, the default CNI network will be joined\ninstead. If at least one entry is present, we will not join the\ndefault network (unless it is part of this list).\nOnly available if NetNS is set to bridge.\nOptional.\nDeprecated: as of podman 4.0 use \"Networks\" instead."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub cni_networks: ::std::vec::Vec<::std::string::String>,
    #[doc = "Command is the container's command.\nIf not given and Image is specified, this will be populated by the\nimage's configuration.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub command: ::std::vec::Vec<::std::string::String>,
    #[doc = "ConmonPidFile is a path at which a PID file for Conmon will be\nplaced.\nIf not given, a default location will be used.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub conmon_pid_file: ::std::option::Option<::std::string::String>,
    #[doc = "ContainerCreateCommand is the command that was used to create this\ncontainer.\nThis will be shown in the output of Inspect() on the container, and\nmay also be used by some tools that wish to recreate the container\n(e.g. `podman generate systemd --new`).\nOptional."]
    #[serde(
        rename = "containerCreateCommand",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub container_create_command: ::std::vec::Vec<::std::string::String>,
    #[doc = "Create the working directory if it doesn't exist.\nIf unset, it doesn't create it.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub create_working_dir: ::std::option::Option<bool>,
    #[doc = "DependencyContainers is an array of containers this container\ndepends on. Dependency containers must be started before this\ncontainer. Dependencies can be specified by name or full/partial ID.\nOptional."]
    #[serde(
        rename = "dependencyContainers",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub dependency_containers: ::std::vec::Vec<::std::string::String>,
    #[doc = "DeviceCgroupRule are device cgroup rules that allow containers\nto use additional types of devices."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub device_cgroup_rule: ::std::vec::Vec<LinuxDeviceCgroup>,
    #[doc = "Devices are devices that will be added to the container.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub devices: ::std::vec::Vec<LinuxDevice>,
    #[doc = "DevicesFrom specifies that this container will mount the device(s) from other container(s).\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub devices_from: ::std::vec::Vec<::std::string::String>,
    #[doc = "DNSOptions is a set of DNS options that will be used in the\ncontainer's resolv.conf, replacing the host's DNS options which are\nused by default.\nConflicts with UseImageResolvConf.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub dns_option: ::std::vec::Vec<::std::string::String>,
    #[doc = "DNSSearch is a set of DNS search domains that will be used in the\ncontainer's resolv.conf, replacing the host's DNS search domains\nwhich are used by default.\nConflicts with UseImageResolvConf.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub dns_search: ::std::vec::Vec<::std::string::String>,
    #[doc = "DNSServers is a set of DNS servers that will be used in the\ncontainer's resolv.conf, replacing the host's DNS Servers which are\nused by default.\nConflicts with UseImageResolvConf.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub dns_server: ::std::vec::Vec<::std::string::String>,
    #[doc = "Entrypoint is the container's entrypoint.\nIf not given and Image is specified, this will be populated by the\nimage's configuration.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub entrypoint: ::std::vec::Vec<::std::string::String>,
    #[doc = "Env is a set of environment variables that will be set in the\ncontainer.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub env: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "EnvHost indicates that the host environment should be added to container\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub env_host: ::std::option::Option<bool>,
    #[doc = "EnvMerge takes the specified environment variables from image and preprocess them before injecting them into the\ncontainer.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub envmerge: ::std::vec::Vec<::std::string::String>,
    #[doc = "Expose is a number of ports that will be forwarded to the container\nif PublishExposedPorts is set.\nExpose is a map of uint16 (port number) to a string representing\nprotocol i.e map[uint16]string. Allowed protocols are \"tcp\", \"udp\", and \"sctp\", or some\ncombination of the three separated by commas.\nIf protocol is set to \"\" we will assume TCP.\nOnly available if NetNS is set to Bridge or Slirp, and\nPublishExposedPorts is set.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub expose: ::std::option::Option<::serde_json::Value>,
    #[doc = "GroupEntry specifies an arbitrary string to append to the container's /etc/group file.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub group_entry: ::std::option::Option<::std::string::String>,
    #[doc = "Groups are a list of supplemental groups the container's user will\nbe granted access to.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub groups: ::std::vec::Vec<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub health_check_on_failure_action: ::std::option::Option<HealthCheckOnFailureAction>,
    #[doc = "HealthLogDestination defines the destination where the log is stored.\nTODO (6.0): In next major release convert it to pointer and use omitempty"]
    #[serde(
        rename = "healthLogDestination",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub health_log_destination: ::std::option::Option<::std::string::String>,
    #[doc = "HealthMaxLogCount is maximum number of attempts in the HealthCheck log file.\n('0' value means an infinite number of attempts in the log file).\nTODO (6.0): In next major release convert it to pointer and use omitempty"]
    #[serde(
        rename = "healthMaxLogCount",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub health_max_log_count: ::std::option::Option<i64>,
    #[doc = "HealthMaxLogSize is the maximum length in characters of stored HealthCheck log\n(\"0\" value means an infinite log length).\nTODO (6.0): In next major release convert it to pointer and use omitempty"]
    #[serde(
        rename = "healthMaxLogSize",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub health_max_log_size: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub healthconfig: ::std::option::Option<Schema2HealthConfig>,
    #[doc = "HostDeviceList is used to recreate the mounted device on inherited containers"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub host_device_list: ::std::vec::Vec<LinuxDevice>,
    #[doc = "HostAdd is a set of hosts which will be added to the container's\netc/hosts file.\nConflicts with UseImageHosts.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub hostadd: ::std::vec::Vec<::std::string::String>,
    #[doc = "Hostname is the container's hostname. If not set, the hostname will\nnot be modified (if UtsNS is not private) or will be set to the\ncontainer ID (if UtsNS is private).\nConflicts with UtsNS if UtsNS is not set to private.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub hostname: ::std::option::Option<::std::string::String>,
    #[doc = "HostUsers is a list of host usernames or UIDs to add to the container\netc/passwd file"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub hostusers: ::std::vec::Vec<::std::string::String>,
    #[doc = "EnvHTTPProxy indicates that the http host proxy environment variables\nshould be added to container\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub httpproxy: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub idmappings: ::std::option::Option<IdMappingOptions>,
    #[doc = "Image is the image the container will be based on. The image will be\nused as the container's root filesystem, and its environment vars,\nvolumes, and other configuration will be applied to the container.\nConflicts with Rootfs.\nAt least one of Image or Rootfs must be specified."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub image: ::std::option::Option<::std::string::String>,
    #[doc = "ImageArch is the user-specified image architecture.\nUsed to select a different variant from a manifest list.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub image_arch: ::std::option::Option<::std::string::String>,
    #[doc = "ImageOS is the user-specified OS of the image.\nUsed to select a different variant from a manifest list.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub image_os: ::std::option::Option<::std::string::String>,
    #[doc = "ImageVariant is the user-specified image variant.\nUsed to select a different variant from a manifest list.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub image_variant: ::std::option::Option<::std::string::String>,
    #[doc = "ImageVolumeMode indicates how image volumes will be created.\nSupported modes are \"ignore\" (do not create), \"tmpfs\" (create as\ntmpfs), and \"anonymous\" (create as anonymous volumes).\nThe default if unset is anonymous.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub image_volume_mode: ::std::option::Option<::std::string::String>,
    #[doc = "Image volumes bind-mount a container-image mount into the container.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub image_volumes: ::std::vec::Vec<ImageVolume>,
    #[doc = "Init specifies that an init binary will be mounted into the\ncontainer, and will be used as PID1.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub init: ::std::option::Option<bool>,
    #[doc = "InitContainerType describes if this container is an init container\nand if so, what type: always or once.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub init_container_type: ::std::option::Option<::std::string::String>,
    #[doc = "InitPath specifies the path to the init binary that will be added if\nInit is specified above. If not specified, the default set in the\nLibpod config will be used. Ignored if Init above is not set.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub init_path: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "intelRdt",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub intel_rdt: ::std::option::Option<LinuxIntelRdt>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub ipcns: ::std::option::Option<Namespace>,
    #[doc = "LabelNested indicates whether or not the container is allowed to\nrun fully nested containers including SELinux labelling.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub label_nested: ::std::option::Option<bool>,
    #[doc = "Labels are key-value pairs that are used to add metadata to\ncontainers.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub labels: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub log_configuration: ::std::option::Option<LogConfigLibpod>,
    #[doc = "Passwd is a container run option that determines if we are validating users/groups before running the container"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub manage_password: ::std::option::Option<bool>,
    #[doc = "Mask is the path we want to mask in the container. This masks the paths\ngiven in addition to the default list.\nOptional"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub mask: ::std::vec::Vec<::std::string::String>,
    #[doc = "Mounts are mounts that will be added to the container.\nThese will supersede Image Volumes and VolumesFrom volumes where\nthere are conflicts.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub mounts: ::std::vec::Vec<Mount>,
    #[doc = "Name is the name the container will be given.\nIf no name is provided, one will be randomly generated.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub netns: ::std::option::Option<Namespace>,
    #[doc = "NetworkOptions are additional options for each network\nOptional."]
    #[serde(default, skip_serializing_if = "::std::collections::HashMap::is_empty")]
    pub network_options:
        ::std::collections::HashMap<::std::string::String, ::std::vec::Vec<::std::string::String>>,
    #[doc = "Map of networks names or ids that the container should join.\nYou can request additional settings for each network, you can\nset network aliases, static ips, static mac address  and the\nnetwork interface name for this container on the specific network.\nIf the map is empty and the bridge network mode is set the container\nwill be joined to the default network.\nOptional."]
    #[serde(
        rename = "Networks",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub networks: ::std::collections::HashMap<::std::string::String, PerNetworkOptions>,
    #[doc = "NoNewPrivileges is whether the container will set the no new\nprivileges flag on create, which disables gaining additional\nprivileges (e.g. via setuid) in the container.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub no_new_privileges: ::std::option::Option<bool>,
    #[doc = "OCIRuntime is the name of the OCI runtime that will be used to create\nthe container.\nIf not specified, the default will be used.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub oci_runtime: ::std::option::Option<::std::string::String>,
    #[doc = "OOMScoreAdj adjusts the score used by the OOM killer to determine\nprocesses to kill for the container's process.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub oom_score_adj: ::std::option::Option<i64>,
    #[doc = "Overlay volumes are named volumes that will be added to the container.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub overlay_volumes: ::std::vec::Vec<OverlayVolume>,
    #[doc = "PasswdEntry specifies an arbitrary string to append to the container's /etc/passwd file.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub passwd_entry: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub personality: ::std::option::Option<LinuxPersonality>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub pidns: ::std::option::Option<Namespace>,
    #[doc = "Pod is the ID of the pod the container will join.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub pod: ::std::option::Option<::std::string::String>,
    #[doc = "PortBindings is a set of ports to map into the container.\nOnly available if NetNS is set to bridge, slirp, or pasta.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub portmappings: ::std::vec::Vec<PortMapping>,
    #[doc = "Privileged is whether the container is privileged.\nPrivileged does the following:\nAdds all devices on the system to the container.\nAdds all capabilities to the container.\nDisables Seccomp, SELinux, and Apparmor confinement.\n(Though SELinux can be manually re-enabled).\nTODO: this conflicts with things.\nTODO: this does more.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub privileged: ::std::option::Option<bool>,
    #[doc = "ProcOpts are the options used for the proc mount."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub procfs_opts: ::std::vec::Vec<::std::string::String>,
    #[doc = "PublishExposedPorts will publish ports specified in the image to\nrandom unused ports (guaranteed to be above 1024) on the host.\nThis is based on ports set in Expose below, and any ports specified\nby the Image (if one is given).\nOnly available if NetNS is set to Bridge or Slirp.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub publish_image_ports: ::std::option::Option<bool>,
    #[doc = "Rlimits are POSIX rlimits to apply to the container.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub r_limits: ::std::vec::Vec<PosixRlimit>,
    #[doc = "RawImageName is the user-specified and unprocessed input referring\nto a local or a remote image.\nOptional, but strongly encouraged to be set if Image is set."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub raw_image_name: ::std::option::Option<::std::string::String>,
    #[doc = "ReadOnlyFilesystem indicates that everything will be mounted\nas read-only.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub read_only_filesystem: ::std::option::Option<bool>,
    #[doc = "ReadWriteTmpfs indicates that when running with a ReadOnlyFilesystem\nmount temporary file systems.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub read_write_tmpfs: ::std::option::Option<bool>,
    #[doc = "Remove indicates if the container should be removed once it has been started\nand exits.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub remove: ::std::option::Option<bool>,
    #[doc = "RemoveImage indicates that the container should remove the image it\nwas created from after it exits.\nOnly allowed if Remove is set to true and Image, not Rootfs, is in\nuse.\nOptional."]
    #[serde(
        rename = "removeImage",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub remove_image: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub resource_limits: ::std::option::Option<LinuxResources>,
    #[doc = "RestartPolicy is the container's restart policy - an action which\nwill be taken when the container exits.\nIf not given, the default policy, which does nothing, will be used.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub restart_policy: ::std::option::Option<::std::string::String>,
    #[doc = "RestartRetries is the number of attempts that will be made to restart\nthe container.\nOnly available when RestartPolicy is set to \"on-failure\".\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub restart_tries: ::std::option::Option<i64>,
    #[doc = "Rootfs is the path to a directory that will be used as the\ncontainer's root filesystem. No modification will be made to the\ndirectory, it will be directly mounted into the container as root.\nConflicts with Image.\nAt least one of Image or Rootfs must be specified."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub rootfs: ::std::option::Option<::std::string::String>,
    #[doc = "RootfsMapping specifies if there are UID/GID mappings to apply to the rootfs.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub rootfs_mapping: ::std::option::Option<::std::string::String>,
    #[doc = "RootfsOverlay tells if rootfs is actually an overlay on top of base path.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub rootfs_overlay: ::std::option::Option<bool>,
    #[doc = "RootfsPropagation is the rootfs propagation mode for the container.\nIf not set, the default of rslave will be used.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub rootfs_propagation: ::std::option::Option<::std::string::String>,
    #[doc = "Determine how to handle the NOTIFY_SOCKET - do we participate or pass it through\n\"container\" - let the OCI runtime deal with it, advertise conmon's MAINPID\n\"conmon-only\" - advertise conmon's MAINPID, send READY when started, don't pass to OCI\n\"ignore\" - unset NOTIFY_SOCKET\nOptional."]
    #[serde(
        rename = "sdnotifyMode",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub sdnotify_mode: ::std::option::Option<::std::string::String>,
    #[doc = "SeccompPolicy determines which seccomp profile gets applied\nthe container. valid values: empty,default,image"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub seccomp_policy: ::std::option::Option<::std::string::String>,
    #[doc = "SeccompProfilePath is the path to a JSON file containing the\ncontainer's Seccomp profile.\nIf not specified, no Seccomp profile will be used.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub seccomp_profile_path: ::std::option::Option<::std::string::String>,
    #[doc = "EnvSecrets are secrets that will be set as environment variables\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub secret_env: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "Secrets are the secrets that will be added to the container\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub secrets: ::std::vec::Vec<Secret>,
    #[doc = "SelinuxProcessLabel is the process label the container will use.\nIf SELinux is enabled and this is not specified, a label will be\nautomatically generated if not specified.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub selinux_opts: ::std::vec::Vec<::std::string::String>,
    #[doc = "ShmSize is the size of the tmpfs to mount in at /dev/shm, in bytes.\nConflicts with ShmSize if IpcNS is not private.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shm_size: ::std::option::Option<i64>,
    #[doc = "ShmSizeSystemd is the size of systemd-specific tmpfs mounts\nspecifically /run, /run/lock, /var/log/journal and /tmp.\nOptional"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shm_size_systemd: ::std::option::Option<i64>,
    #[serde(
        rename = "startupHealthConfig",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub startup_health_config: ::std::option::Option<StartupHealthCheck>,
    #[doc = "Stdin is whether the container will keep its STDIN open.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub stdin: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub stop_signal: ::std::option::Option<Signal>,
    #[doc = "StopTimeout is a timeout between the container's stop signal being\nsent and SIGKILL being sent.\nIf not provided, the default will be used.\nIf 0 is used, stop signal will not be sent, and SIGKILL will be sent\ninstead.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub stop_timeout: ::std::option::Option<i64>,
    #[doc = "StorageOpts is the container's storage options\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub storage_opts: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "Sysctl sets kernel parameters for the container"]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub sysctl: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "Systemd is whether the container will be started in systemd mode.\nValid options are \"true\", \"false\", and \"always\".\n\"true\" enables this mode only if the binary run in the container is\nsbin/init or systemd. \"always\" unconditionally enables systemd mode.\n\"false\" unconditionally disables systemd mode.\nIf enabled, mounts and stop signal will be modified.\nIf set to \"always\" or set to \"true\" and conditionally triggered,\nconflicts with StopSignal.\nIf not specified, \"false\" will be assumed.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub systemd: ::std::option::Option<::std::string::String>,
    #[doc = "Terminal is whether the container will create a PTY.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub terminal: ::std::option::Option<bool>,
    #[doc = "IO read rate limit per cgroup per device, bytes per second"]
    #[serde(
        rename = "throttleReadBpsDevice",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub throttle_read_bps_device:
        ::std::collections::HashMap<::std::string::String, LinuxThrottleDevice>,
    #[doc = "IO read rate limit per cgroup per device, IO per second"]
    #[serde(
        rename = "throttleReadIOPSDevice",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub throttle_read_iops_device:
        ::std::collections::HashMap<::std::string::String, LinuxThrottleDevice>,
    #[doc = "IO write rate limit per cgroup per device, bytes per second"]
    #[serde(
        rename = "throttleWriteBpsDevice",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub throttle_write_bps_device:
        ::std::collections::HashMap<::std::string::String, LinuxThrottleDevice>,
    #[doc = "IO write rate limit per cgroup per device, IO per second"]
    #[serde(
        rename = "throttleWriteIOPSDevice",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub throttle_write_iops_device:
        ::std::collections::HashMap<::std::string::String, LinuxThrottleDevice>,
    #[doc = "Timeout is a maximum time in seconds the container will run before\nmain process is sent SIGKILL.\nIf 0 is used, signal will not be sent. Container can run indefinitely\nif they do not stop after the default termination signal.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub timeout: ::std::option::Option<i64>,
    #[doc = "Timezone is the timezone inside the container.\nLocal means it has the same timezone as the host machine\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub timezone: ::std::option::Option<::std::string::String>,
    #[doc = "Umask is the umask the init process of the container will be run with."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub umask: ::std::option::Option<::std::string::String>,
    #[doc = "CgroupConf are key-value options passed into the container runtime\nthat are used to configure cgroup v2.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub unified: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "Unmask a path in the container. Some paths are masked by default,\npreventing them from being accessed within the container; this undoes\nthat masking. If ALL is passed, all paths will be unmasked.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub unmask: ::std::vec::Vec<::std::string::String>,
    #[doc = "UnsetEnv unsets the specified default environment variables from the image or from built-in or containers.conf\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub unsetenv: ::std::vec::Vec<::std::string::String>,
    #[doc = "UnsetEnvAll unsetall default environment variables from the image or from built-in or containers.conf\nUnsetEnvAll unsets all default environment variables from the image or from built-in\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub unsetenvall: ::std::option::Option<bool>,
    #[doc = "UseImageHostname indicates that /etc/hostname should not be managed by\nPodman, and instead sourced from the image.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub use_image_hostname: ::std::option::Option<bool>,
    #[doc = "UseImageHosts indicates that /etc/hosts should not be managed by\nPodman, and instead sourced from the image.\nConflicts with HostAdd.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub use_image_hosts: ::std::option::Option<bool>,
    #[doc = "UseImageResolvConf indicates that resolv.conf should not be managed\nby Podman, but instead sourced from the image.\nConflicts with DNSServer, DNSSearch, DNSOption.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub use_image_resolve_conf: ::std::option::Option<bool>,
    #[doc = "User is the user the container will be run as.\nCan be given as a UID or a username; if a username, it will be\nresolved within the container, using the container's /etc/passwd.\nIf unset, the container will be run as root.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub user: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub userns: ::std::option::Option<Namespace>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub utsns: ::std::option::Option<Namespace>,
    #[doc = "Volatile specifies whether the container storage can be optimized\nat the cost of not syncing all the dirty files in memory.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub volatile: ::std::option::Option<bool>,
    #[doc = "Volumes are named volumes that will be added to the container.\nThese will supersede Image Volumes and VolumesFrom volumes where\nthere are conflicts.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub volumes: ::std::vec::Vec<NamedVolume>,
    #[doc = "VolumesFrom is a set of containers whose volumes will be added to\nthis container. The name or ID of the container must be provided, and\nmay optionally be followed by a : and then one or more\ncomma-separated options. Valid options are 'ro', 'rw', and 'z'.\nOptions will be used for all volumes sourced from the container.\nOptional."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub volumes_from: ::std::vec::Vec<::std::string::String>,
    #[doc = "Weight per cgroup per device, can override BlkioWeight"]
    #[serde(
        rename = "weightDevice",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub weight_device: ::std::collections::HashMap<::std::string::String, LinuxWeightDevice>,
    #[doc = "WorkDir is the container's working directory.\nIf unset, the default, /, will be used.\nOptional."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub work_dir: ::std::option::Option<::std::string::String>,
}
#[doc = "`StartupHealthCheck`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct StartupHealthCheck {
    #[serde(
        rename = "Interval",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub interval: ::std::option::Option<Duration>,
    #[doc = "Retries is the number of consecutive failures needed to consider a container as unhealthy.\nZero means inherit."]
    #[serde(
        rename = "Retries",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub retries: ::std::option::Option<i64>,
    #[serde(
        rename = "StartInterval",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub start_interval: ::std::option::Option<Duration>,
    #[serde(
        rename = "StartPeriod",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub start_period: ::std::option::Option<Duration>,
    #[doc = "Successes are the number of successes required to mark the startup HC\nas passed.\nIf set to 0, a single success will mark the HC as passed."]
    #[serde(
        rename = "Successes",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub successes: ::std::option::Option<i64>,
    #[doc = "Test is the test to perform to check that the container is healthy.\nAn empty slice means to inherit the default.\nThe options are:\n{} : inherit healthcheck\n{\"NONE\"} : disable healthcheck\n{\"CMD\", args...} : exec arguments directly\n{\"CMD-SHELL\", command} : run command with system's default shell"]
    #[serde(
        rename = "Test",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub test: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "Timeout",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub timeout: ::std::option::Option<Duration>,
}
#[doc = "StoreInfo describes the container storage and its\nattributes"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct StoreInfo {
    #[serde(
        rename = "configFile",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub config_file: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "containerStore",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub container_store: ::std::option::Option<ContainerStore>,
    #[serde(
        rename = "graphDriverName",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub graph_driver_name: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "graphOptions",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::serde_json::Map::is_empty"
    )]
    pub graph_options: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    #[serde(
        rename = "graphRoot",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub graph_root: ::std::option::Option<::std::string::String>,
    #[doc = "GraphRootAllocated is how much space the graphroot has in bytes"]
    #[serde(
        rename = "graphRootAllocated",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub graph_root_allocated: ::std::option::Option<i64>,
    #[doc = "GraphRootUsed is how much of graphroot is used in bytes"]
    #[serde(
        rename = "graphRootUsed",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub graph_root_used: ::std::option::Option<i64>,
    #[serde(
        rename = "graphStatus",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub graph_status: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(
        rename = "imageCopyTmpDir",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub image_copy_tmp_dir: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "imageStore",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub image_store: ::std::option::Option<ImageStore>,
    #[serde(
        rename = "runRoot",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub run_root: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "transientStore",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub transient_store: ::std::option::Option<bool>,
    #[serde(
        rename = "volumePath",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub volume_path: ::std::option::Option<::std::string::String>,
}
#[doc = "We need to override the json decoder to accept both options."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct StrSlice(pub ::std::vec::Vec<::std::string::String>);
impl ::std::ops::Deref for StrSlice {
    type Target = ::std::vec::Vec<::std::string::String>;
    fn deref(&self) -> &::std::vec::Vec<::std::string::String> {
        &self.0
    }
}
impl ::std::convert::From<StrSlice> for ::std::vec::Vec<::std::string::String> {
    fn from(value: StrSlice) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::vec::Vec<::std::string::String>> for StrSlice {
    fn from(value: ::std::vec::Vec<::std::string::String>) -> Self {
        Self(value)
    }
}
#[doc = "`Subnet`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct Subnet {
    #[doc = "Gateway IP for this Network."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub gateway: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub lease_range: ::std::option::Option<LeaseRange>,
    #[doc = "Subnet for this Network in CIDR form."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub subnet: ::std::option::Option<::std::string::String>,
}
#[doc = "`Summary`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct Summary {
    #[doc = "Number of containers using this image. Includes both stopped and running\ncontainers.\n\nThis size is not calculated by default, and depends on which API endpoint\nis used. `-1` indicates that the value has not been set / calculated."]
    #[serde(rename = "Containers")]
    pub containers: i64,
    #[doc = "Date and time at which the image was created as a Unix timestamp\n(number of seconds since EPOCH)."]
    #[serde(rename = "Created")]
    pub created: i64,
    #[doc = "ID is the content-addressable ID of an image.\n\nThis identifier is a content-addressable digest calculated from the\nimage's configuration (which includes the digests of layers used by\nthe image).\n\nNote that this digest differs from the `RepoDigests` below, which\nholds digests of image manifests that reference the image."]
    #[serde(rename = "Id")]
    pub id: ::std::string::String,
    #[doc = "User-defined key/value metadata."]
    #[serde(deserialize_with = "null_default", rename = "Labels")]
    pub labels: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "Manifests is a list of image manifests available in this image.  It\nprovides a more detailed view of the platform-specific image manifests or\nother image-attached data like build attestations.\n\nWARNING: This is experimental and may change at any time without any backward\ncompatibility."]
    #[serde(
        rename = "Manifests",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub manifests: ::std::vec::Vec<ManifestSummary>,
    #[doc = "ID of the parent image.\n\nDepending on how the image was created, this field may be empty and\nis only set for images that were built/created locally. This field\nis empty if the image was pulled from an image registry."]
    #[serde(rename = "ParentId")]
    pub parent_id: ::std::string::String,
    #[doc = "List of content-addressable digests of locally available image manifests\nthat the image is referenced from. Multiple manifests can refer to the\nsame image.\n\nThese digests are usually only available if the image was either pulled\nfrom a registry, or if the image was pushed to a registry, which is when\nthe manifest is generated and its digest calculated."]
    #[serde(deserialize_with = "null_default", rename = "RepoDigests")]
    pub repo_digests: ::std::vec::Vec<::std::string::String>,
    #[doc = "List of image names/tags in the local image cache that reference this\nimage.\n\nMultiple image tags can refer to the same image, and this list may be\nempty if no tags reference the image, in which case the image is\n\"untagged\", in which case it can still be referenced by its ID."]
    #[serde(deserialize_with = "null_default", rename = "RepoTags")]
    pub repo_tags: ::std::vec::Vec<::std::string::String>,
    #[doc = "Total size of image layers that are shared between this image and other\nimages.\n\nThis size is not calculated by default. `-1` indicates that the value\nhas not been set / calculated."]
    #[serde(rename = "SharedSize")]
    pub shared_size: i64,
    #[doc = "Total size of the image including all layers it is composed of."]
    #[serde(rename = "Size")]
    pub size: i64,
    #[doc = "Total size of the image including all layers it is composed of.\n\nDeprecated: this field is omitted in API v1.44, but kept for backward compatibility. Use Size instead."]
    #[serde(
        rename = "VirtualSize",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub virtual_size: ::std::option::Option<i64>,
}
#[doc = "SummaryNetworkSettings provides a summary of container's networks\nin /containers/json"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct SummaryNetworkSettings {
    #[serde(
        rename = "Networks",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub networks: ::std::collections::HashMap<::std::string::String, EndpointSettings>,
}
#[doc = "SystemCheckReport provides a report of what a storage consistency check\nfound, and if we removed anything that was damaged, what we removed."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct SystemCheckReport {
    #[serde(
        rename = "Containers",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub containers:
        ::std::collections::HashMap<::std::string::String, ::std::vec::Vec<::std::string::String>>,
    #[serde(
        rename = "Errors",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub errors: ::std::option::Option<bool>,
    #[serde(
        rename = "Images",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub images:
        ::std::collections::HashMap<::std::string::String, ::std::vec::Vec<::std::string::String>>,
    #[serde(
        rename = "Layers",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub layers:
        ::std::collections::HashMap<::std::string::String, ::std::vec::Vec<::std::string::String>>,
    #[serde(
        rename = "RemovedContainers",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub removed_containers:
        ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(
        rename = "RemovedImages",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub removed_images:
        ::std::collections::HashMap<::std::string::String, ::std::vec::Vec<::std::string::String>>,
    #[serde(
        rename = "RemovedLayers",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub removed_layers: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "ROImages",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub ro_images:
        ::std::collections::HashMap<::std::string::String, ::std::vec::Vec<::std::string::String>>,
    #[serde(
        rename = "ROLayers",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub ro_layers:
        ::std::collections::HashMap<::std::string::String, ::std::vec::Vec<::std::string::String>>,
}
#[doc = "SystemComponentVersion is the type used by pkg/domain/entities"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct SystemComponentVersion {
    #[serde(
        rename = "ApiVersion",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub api_version: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Arch",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub arch: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "BuildTime",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub build_time: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Components",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub components: ::std::vec::Vec<ComponentVersion>,
    #[serde(
        rename = "Experimental",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub experimental: ::std::option::Option<bool>,
    #[serde(
        rename = "GitCommit",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub git_commit: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "GoVersion",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub go_version: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "KernelVersion",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub kernel_version: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "MinAPIVersion",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub min_api_version: ::std::option::Option<::std::string::String>,
    #[serde(rename = "Os", skip_serializing_if = "::std::option::Option::is_none")]
    pub os: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Platform",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub platform: ::std::option::Option<SystemComponentVersionPlatform>,
    #[serde(
        rename = "Version",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub version: ::std::option::Option<::std::string::String>,
}
#[doc = "`SystemComponentVersionPlatform`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct SystemComponentVersionPlatform {
    #[serde(
        rename = "Name",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
}
#[doc = "SystemDfContainerReport describes a container for use with df"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct SystemDfContainerReport {
    #[serde(
        rename = "Command",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub command: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "ContainerID",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub container_id: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Created",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub created: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Image",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub image: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "LocalVolumes",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub local_volumes: ::std::option::Option<i64>,
    #[serde(
        rename = "Names",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub names: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "RWSize",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub rw_size: ::std::option::Option<i64>,
    #[serde(
        rename = "Size",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub size: ::std::option::Option<i64>,
    #[serde(
        rename = "Status",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub status: ::std::option::Option<::std::string::String>,
}
#[doc = "SystemDfImageReport describes an image for use with df"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct SystemDfImageReport {
    #[serde(
        rename = "Containers",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub containers: ::std::option::Option<i64>,
    #[serde(
        rename = "Created",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub created: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "ImageID",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub image_id: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Repository",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub repository: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "SharedSize",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub shared_size: ::std::option::Option<i64>,
    #[serde(
        rename = "Size",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub size: ::std::option::Option<i64>,
    #[serde(rename = "Tag", skip_serializing_if = "::std::option::Option::is_none")]
    pub tag: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "UniqueSize",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub unique_size: ::std::option::Option<i64>,
}
#[doc = "SystemDfReport describes the response for df information"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct SystemDfReport {
    #[serde(
        rename = "Containers",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub containers: ::std::vec::Vec<SystemDfContainerReport>,
    #[serde(
        rename = "Images",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub images: ::std::vec::Vec<SystemDfImageReport>,
    #[serde(
        rename = "ImagesSize",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub images_size: ::std::option::Option<i64>,
    #[serde(
        rename = "Volumes",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub volumes: ::std::vec::Vec<SystemDfVolumeReport>,
}
#[doc = "SystemDfVolumeReport describes a volume and its size"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct SystemDfVolumeReport {
    #[serde(
        rename = "Links",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub links: ::std::option::Option<i64>,
    #[serde(
        rename = "ReclaimableSize",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub reclaimable_size: ::std::option::Option<i64>,
    #[serde(
        rename = "Size",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub size: ::std::option::Option<i64>,
    #[serde(
        rename = "VolumeName",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub volume_name: ::std::option::Option<::std::string::String>,
}
#[doc = "`SystemPruneReport`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct SystemPruneReport {
    #[serde(
        rename = "ContainerPruneReports",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub container_prune_reports: ::std::vec::Vec<PruneReport>,
    #[serde(
        rename = "ImagePruneReports",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub image_prune_reports: ::std::vec::Vec<PruneReport>,
    #[serde(
        rename = "NetworkPruneReports",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub network_prune_reports: ::std::vec::Vec<NetworkPruneReport>,
    #[serde(
        rename = "PodPruneReport",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub pod_prune_report: ::std::vec::Vec<PodPruneReport>,
    #[serde(
        rename = "ReclaimedSpace",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub reclaimed_space: ::std::option::Option<i64>,
    #[serde(
        rename = "VolumePruneReports",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub volume_prune_reports: ::std::vec::Vec<PruneReport>,
}
#[doc = "Task carries the information about one backend task"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct Task {
    #[serde(
        rename = "EndpointID",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub endpoint_id: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "EndpointIP",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub endpoint_ip: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Info",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub info: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(
        rename = "Name",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
}
#[doc = "ThrottleDevice is a structure that holds device:rate_per_second pair"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ThrottleDevice {
    #[serde(
        rename = "Path",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub path: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Rate",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub rate: ::std::option::Option<i64>,
}
#[doc = "`TmpfsOptions`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct TmpfsOptions {
    #[serde(
        rename = "Mode",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub mode: ::std::option::Option<FileMode>,
    #[doc = "Options to be passed to the tmpfs mount. An array of arrays. Flag\noptions should be provided as 1-length arrays. Other types should be\nprovided as 2-length arrays, where the first item is the key and the\nsecond the value."]
    #[serde(
        rename = "Options",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub options: ::std::vec::Vec<::std::vec::Vec<::std::string::String>>,
    #[doc = "Size sets the size of the tmpfs, in bytes.\n\nThis will be converted to an operating system specific value\ndepending on the host. For example, on linux, it will be converted to\nuse a 'k', 'm' or 'g' syntax. BSD, though not widely supported with\ndocker, uses a straight byte value.\n\nPercentages are not supported."]
    #[serde(
        rename = "SizeBytes",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub size_bytes: ::std::option::Option<i64>,
}
#[doc = "This description is taken verbatim from the CSI Spec:\n\nA topological domain is a sub-division of a cluster, like \"region\",\n\"zone\", \"rack\", etc.\nA topological segment is a specific instance of a topological domain,\nlike \"zone3\", \"rack3\", etc.\nFor example {\"com.company/zone\": \"Z1\", \"com.company/rack\": \"R3\"}\nValid keys have two segments: an OPTIONAL prefix and name, separated\nby a slash (/), for example: \"com.company.example/zone\".\nThe key name segment is REQUIRED. The prefix is OPTIONAL.\nThe key name MUST be 63 characters or less, begin and end with an\nalphanumeric character ([a-z0-9A-Z]), and contain only dashes (-),\nunderscores (_), dots (.), or alphanumerics in between, for example\n\"zone\".\nThe key prefix MUST be 63 characters or less, begin and end with a\nlower-case alphanumeric character ([a-z0-9]), contain only\ndashes (-), dots (.), or lower-case alphanumerics in between, and\nfollow domain name notation format\n(https://tools.ietf.org/html/rfc1035#section-2.3.1).\nThe key prefix SHOULD include the plugin's host company name and/or\nthe plugin name, to minimize the possibility of collisions with keys\nfrom other plugins.\nIf a key prefix is specified, it MUST be identical across all\ntopology keys returned by the SP (across all RPCs).\nKeys MUST be case-insensitive. Meaning the keys \"Zone\" and \"zone\"\nMUST not both exist.\nEach value (topological segment) MUST contain 1 or more strings.\nEach string MUST be 63 characters or less and begin and end with an\nalphanumeric character with '-', '_', '.', or alphanumerics in\nbetween."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct Topology {
    #[serde(
        rename = "Segments",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub segments: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
}
#[doc = "TopologyRequirement expresses the user's requirements for a volume's\naccessible topology."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct TopologyRequirement {
    #[doc = "Preferred is a list of Topologies that the volume should attempt to be\nprovisioned in.\n\nTaken from the CSI spec:\n\nSpecifies the list of topologies the CO would prefer the volume to\nbe provisioned in.\n\nThis field is OPTIONAL. If TopologyRequirement is specified either\nrequisite or preferred or both MUST be specified.\n\nAn SP MUST attempt to make the provisioned volume available using\nthe preferred topologies in order from first to last.\n\nIf requisite is specified, all topologies in preferred list MUST\nalso be present in the list of requisite topologies.\n\nIf the SP is unable to make the provisioned volume available\nfrom any of the preferred topologies, the SP MAY choose a topology\nfrom the list of requisite topologies.\nIf the list of requisite topologies is not specified, then the SP\nMAY choose from the list of all possible topologies.\nIf the list of requisite topologies is specified and the SP is\nunable to make the provisioned volume available from any of the\nrequisite topologies it MUST fail the CreateVolume call.\n\nExample 1:\nGiven a volume should be accessible from a single zone, and\nrequisite =\n{\"region\": \"R1\", \"zone\": \"Z2\"},\n{\"region\": \"R1\", \"zone\": \"Z3\"}\npreferred =\n{\"region\": \"R1\", \"zone\": \"Z3\"}\nthen the SP SHOULD first attempt to make the provisioned volume\navailable from \"zone\" \"Z3\" in the \"region\" \"R1\" and fall back to\n\"zone\" \"Z2\" in the \"region\" \"R1\" if that is not possible.\n\nExample 2:\nGiven a volume should be accessible from a single zone, and\nrequisite =\n{\"region\": \"R1\", \"zone\": \"Z2\"},\n{\"region\": \"R1\", \"zone\": \"Z3\"},\n{\"region\": \"R1\", \"zone\": \"Z4\"},\n{\"region\": \"R1\", \"zone\": \"Z5\"}\npreferred =\n{\"region\": \"R1\", \"zone\": \"Z4\"},\n{\"region\": \"R1\", \"zone\": \"Z2\"}\nthen the SP SHOULD first attempt to make the provisioned volume\naccessible from \"zone\" \"Z4\" in the \"region\" \"R1\" and fall back to\n\"zone\" \"Z2\" in the \"region\" \"R1\" if that is not possible. If that\nis not possible, the SP may choose between either the \"zone\"\n\"Z3\" or \"Z5\" in the \"region\" \"R1\".\n\nExample 3:\nGiven a volume should be accessible from TWO zones (because an\nopaque parameter in CreateVolumeRequest, for example, specifies\nthe volume is accessible from two zones, aka synchronously\nreplicated), and\nrequisite =\n{\"region\": \"R1\", \"zone\": \"Z2\"},\n{\"region\": \"R1\", \"zone\": \"Z3\"},\n{\"region\": \"R1\", \"zone\": \"Z4\"},\n{\"region\": \"R1\", \"zone\": \"Z5\"}\npreferred =\n{\"region\": \"R1\", \"zone\": \"Z5\"},\n{\"region\": \"R1\", \"zone\": \"Z3\"}\nthen the SP SHOULD first attempt to make the provisioned volume\naccessible from the combination of the two \"zones\" \"Z5\" and \"Z3\" in\nthe \"region\" \"R1\". If that's not possible, it should fall back to\na combination of \"Z5\" and other possibilities from the list of\nrequisite. If that's not possible, it should fall back  to a\ncombination of \"Z3\" and other possibilities from the list of\nrequisite. If that's not possible, it should fall back  to a\ncombination of other possibilities from the list of requisite."]
    #[serde(
        rename = "Preferred",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub preferred: ::std::vec::Vec<Topology>,
    #[doc = "Requisite specifies a list of Topologies, at least one of which the\nvolume must be accessible from.\n\nTaken verbatim from the CSI Spec:\n\nSpecifies the list of topologies the provisioned volume MUST be\naccessible from.\nThis field is OPTIONAL. If TopologyRequirement is specified either\nrequisite or preferred or both MUST be specified.\n\nIf requisite is specified, the provisioned volume MUST be\naccessible from at least one of the requisite topologies.\n\nGiven\nx = number of topologies provisioned volume is accessible from\nn = number of requisite topologies\nThe CO MUST ensure n >= 1. The SP MUST ensure x >= 1\nIf x==n, then the SP MUST make the provisioned volume available to\nall topologies from the list of requisite topologies. If it is\nunable to do so, the SP MUST fail the CreateVolume call.\nFor example, if a volume should be accessible from a single zone,\nand requisite =\n{\"region\": \"R1\", \"zone\": \"Z2\"}\nthen the provisioned volume MUST be accessible from the \"region\"\n\"R1\" and the \"zone\" \"Z2\".\nSimilarly, if a volume should be accessible from two zones, and\nrequisite =\n{\"region\": \"R1\", \"zone\": \"Z2\"},\n{\"region\": \"R1\", \"zone\": \"Z3\"}\nthen the provisioned volume MUST be accessible from the \"region\"\n\"R1\" and both \"zone\" \"Z2\" and \"zone\" \"Z3\".\n\nIf x<n, then the SP SHALL choose x unique topologies from the list\nof requisite topologies. If it is unable to do so, the SP MUST fail\nthe CreateVolume call.\nFor example, if a volume should be accessible from a single zone,\nand requisite =\n{\"region\": \"R1\", \"zone\": \"Z2\"},\n{\"region\": \"R1\", \"zone\": \"Z3\"}\nthen the SP may choose to make the provisioned volume available in\neither the \"zone\" \"Z2\" or the \"zone\" \"Z3\" in the \"region\" \"R1\".\nSimilarly, if a volume should be accessible from two zones, and\nrequisite =\n{\"region\": \"R1\", \"zone\": \"Z2\"},\n{\"region\": \"R1\", \"zone\": \"Z3\"},\n{\"region\": \"R1\", \"zone\": \"Z4\"}\nthen the provisioned volume MUST be accessible from any combination\nof two unique topologies: e.g. \"R1/Z2\" and \"R1/Z3\", or \"R1/Z2\" and\n\"R1/Z4\", or \"R1/Z3\" and \"R1/Z4\".\n\nIf x>n, then the SP MUST make the provisioned volume available from\nall topologies from the list of requisite topologies and MAY choose\nthe remaining x-n unique topologies from the list of all possible\ntopologies. If it is unable to do so, the SP MUST fail the\nCreateVolume call.\nFor example, if a volume should be accessible from two zones, and\nrequisite =\n{\"region\": \"R1\", \"zone\": \"Z2\"}\nthen the provisioned volume MUST be accessible from the \"region\"\n\"R1\" and the \"zone\" \"Z2\" and the SP may select the second zone\nindependently, e.g. \"R1/Z4\"."]
    #[serde(
        rename = "Requisite",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub requisite: ::std::vec::Vec<Topology>,
}
#[doc = "`Type`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
#[serde(transparent)]
pub struct Type(pub ::std::string::String);
impl ::std::ops::Deref for Type {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Type> for ::std::string::String {
    fn from(value: Type) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Type {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::std::fmt::Display for Type {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
impl ::std::str::FromStr for Type {
    type Err = ::std::convert::Infallible;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.to_string()))
    }
}
#[doc = "Intentionally empty."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct TypeBlock(pub ::serde_json::Map<::std::string::String, ::serde_json::Value>);
impl ::std::ops::Deref for TypeBlock {
    type Target = ::serde_json::Map<::std::string::String, ::serde_json::Value>;
    fn deref(&self) -> &::serde_json::Map<::std::string::String, ::serde_json::Value> {
        &self.0
    }
}
impl ::std::convert::From<TypeBlock>
    for ::serde_json::Map<::std::string::String, ::serde_json::Value>
{
    fn from(value: TypeBlock) -> Self {
        value.0
    }
}
impl ::std::convert::From<::serde_json::Map<::std::string::String, ::serde_json::Value>>
    for TypeBlock
{
    fn from(value: ::serde_json::Map<::std::string::String, ::serde_json::Value>) -> Self {
        Self(value)
    }
}
#[doc = "TypeMount contains options for using a volume as a Mount-type\nvolume."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct TypeMount {
    #[doc = "FsType specifies the filesystem type for the mount volume. Optional."]
    #[serde(
        rename = "FsType",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub fs_type: ::std::option::Option<::std::string::String>,
    #[doc = "MountFlags defines flags to pass when mounting the volume. Optional."]
    #[serde(
        rename = "MountFlags",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub mount_flags: ::std::vec::Vec<::std::string::String>,
}
#[doc = "`Ulimit`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct Ulimit {
    #[serde(
        rename = "Hard",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub hard: ::std::option::Option<i64>,
    #[serde(
        rename = "Name",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Soft",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub soft: ::std::option::Option<i64>,
}
#[doc = "Those attributes can be updated at runtime."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct UpdateConfig {
    #[serde(
        rename = "BlkioDeviceReadBps",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub blkio_device_read_bps: ::std::vec::Vec<ThrottleDevice>,
    #[serde(
        rename = "BlkioDeviceReadIOps",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub blkio_device_read_i_ops: ::std::vec::Vec<ThrottleDevice>,
    #[serde(
        rename = "BlkioDeviceWriteBps",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub blkio_device_write_bps: ::std::vec::Vec<ThrottleDevice>,
    #[serde(
        rename = "BlkioDeviceWriteIOps",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub blkio_device_write_i_ops: ::std::vec::Vec<ThrottleDevice>,
    #[serde(
        rename = "BlkioWeight",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub blkio_weight: ::std::option::Option<i64>,
    #[serde(
        rename = "BlkioWeightDevice",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub blkio_weight_device: ::std::vec::Vec<WeightDevice>,
    #[doc = "Applicable to UNIX platforms"]
    #[serde(
        rename = "CgroupParent",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cgroup_parent: ::std::option::Option<::std::string::String>,
    #[doc = "Applicable to Windows"]
    #[serde(
        rename = "CpuCount",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpu_count: ::std::option::Option<i64>,
    #[serde(
        rename = "CpuPercent",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpu_percent: ::std::option::Option<i64>,
    #[serde(
        rename = "CpuPeriod",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpu_period: ::std::option::Option<i64>,
    #[serde(
        rename = "CpuQuota",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpu_quota: ::std::option::Option<i64>,
    #[serde(
        rename = "CpuRealtimePeriod",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpu_realtime_period: ::std::option::Option<i64>,
    #[serde(
        rename = "CpuRealtimeRuntime",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpu_realtime_runtime: ::std::option::Option<i64>,
    #[doc = "Applicable to all platforms"]
    #[serde(
        rename = "CpuShares",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpu_shares: ::std::option::Option<i64>,
    #[serde(
        rename = "CpusetCpus",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpuset_cpus: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "CpusetMems",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cpuset_mems: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "DeviceCgroupRules",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub device_cgroup_rules: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "DeviceRequests",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub device_requests: ::std::vec::Vec<DeviceRequest>,
    #[serde(
        rename = "Devices",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub devices: ::std::vec::Vec<DeviceMapping>,
    #[serde(
        rename = "IOMaximumBandwidth",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub io_maximum_bandwidth: ::std::option::Option<i64>,
    #[serde(
        rename = "IOMaximumIOps",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub io_maximum_i_ops: ::std::option::Option<i64>,
    #[doc = "KernelMemory specifies the kernel memory limit (in bytes) for the container.\nDeprecated: kernel 5.4 deprecated kmem.limit_in_bytes."]
    #[serde(
        rename = "KernelMemory",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub kernel_memory: ::std::option::Option<i64>,
    #[serde(
        rename = "KernelMemoryTCP",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub kernel_memory_tcp: ::std::option::Option<i64>,
    #[serde(
        rename = "Memory",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub memory: ::std::option::Option<i64>,
    #[serde(
        rename = "MemoryReservation",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub memory_reservation: ::std::option::Option<i64>,
    #[serde(
        rename = "MemorySwap",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub memory_swap: ::std::option::Option<i64>,
    #[serde(
        rename = "MemorySwappiness",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub memory_swappiness: ::std::option::Option<i64>,
    #[serde(
        rename = "NanoCpus",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub nano_cpus: ::std::option::Option<i64>,
    #[serde(
        rename = "OomKillDisable",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub oom_kill_disable: ::std::option::Option<bool>,
    #[serde(
        rename = "PidsLimit",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub pids_limit: ::std::option::Option<i64>,
    #[serde(
        rename = "RestartPolicy",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub restart_policy: ::std::option::Option<RestartPolicy>,
    #[serde(
        rename = "Ulimits",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub ulimits: ::std::vec::Vec<Ulimit>,
}
#[doc = "`UpdateContainerDevicesLimits`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct UpdateContainerDevicesLimits {
    #[doc = "Block IO weight (relative device weight) in the form:\n```[{\"Path\": \"device_path\", \"Weight\": weight}]```"]
    #[serde(
        rename = "BlkIOWeightDevice",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub blk_io_weight_device: ::std::vec::Vec<WeightDevice>,
    #[doc = "Limit read rate (bytes per second) from a device, in the form:\n```[{\"Path\": \"device_path\", \"Rate\": rate}]```"]
    #[serde(
        rename = "DeviceReadBPs",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub device_read_b_ps: ::std::vec::Vec<ThrottleDevice>,
    #[doc = "Limit read rate (IO per second) from a device, in the form:\n```[{\"Path\": \"device_path\", \"Rate\": rate}]```"]
    #[serde(
        rename = "DeviceReadIOPs",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub device_read_io_ps: ::std::vec::Vec<ThrottleDevice>,
    #[doc = "Limit write rate (bytes per second) to a device, in the form:\n```[{\"Path\": \"device_path\", \"Rate\": rate}]```"]
    #[serde(
        rename = "DeviceWriteBPs",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub device_write_b_ps: ::std::vec::Vec<ThrottleDevice>,
    #[doc = "Limit write rate (IO per second) to a device, in the form:\n```[{\"Path\": \"device_path\", \"Rate\": rate}]```"]
    #[serde(
        rename = "DeviceWriteIOPs",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub device_write_io_ps: ::std::vec::Vec<ThrottleDevice>,
}
#[doc = "UpdateEntities used to wrap the oci resource spec in a swagger model"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct UpdateEntities {
    #[doc = "Block IO weight (relative device weight) in the form:\n```[{\"Path\": \"device_path\", \"Weight\": weight}]```"]
    #[serde(
        rename = "BlkIOWeightDevice",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub blk_io_weight_device: ::std::vec::Vec<WeightDevice>,
    #[serde(
        rename = "blockIO",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub block_io: ::std::option::Option<LinuxBlockIo>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cpu: ::std::option::Option<LinuxCpu>,
    #[doc = "Limit read rate (bytes per second) from a device, in the form:\n```[{\"Path\": \"device_path\", \"Rate\": rate}]```"]
    #[serde(
        rename = "DeviceReadBPs",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub device_read_b_ps: ::std::vec::Vec<ThrottleDevice>,
    #[doc = "Limit read rate (IO per second) from a device, in the form:\n```[{\"Path\": \"device_path\", \"Rate\": rate}]```"]
    #[serde(
        rename = "DeviceReadIOPs",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub device_read_io_ps: ::std::vec::Vec<ThrottleDevice>,
    #[doc = "Limit write rate (bytes per second) to a device, in the form:\n```[{\"Path\": \"device_path\", \"Rate\": rate}]```"]
    #[serde(
        rename = "DeviceWriteBPs",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub device_write_b_ps: ::std::vec::Vec<ThrottleDevice>,
    #[doc = "Limit write rate (IO per second) to a device, in the form:\n```[{\"Path\": \"device_path\", \"Rate\": rate}]```"]
    #[serde(
        rename = "DeviceWriteIOPs",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub device_write_io_ps: ::std::vec::Vec<ThrottleDevice>,
    #[doc = "Devices configures the device allowlist."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub devices: ::std::vec::Vec<LinuxDeviceCgroup>,
    #[doc = "HealthCmd set a healthcheck command for the container. ('none' disables the existing healthcheck)"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub health_cmd: ::std::option::Option<::std::string::String>,
    #[doc = "HealthInterval set an interval for the healthcheck.\n(a value of disable results in no automatic timer setup) Changing this setting resets timer."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub health_interval: ::std::option::Option<::std::string::String>,
    #[doc = "HealthLogDestination set the destination of the HealthCheck log.\nDirectory path, local or events_logger (local use container state file)\nWarning: Changing this setting may cause the loss of previous logs!"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub health_log_destination: ::std::option::Option<::std::string::String>,
    #[doc = "HealthMaxLogCount set maximum number of attempts in the HealthCheck log file.\n('0' value means an infinite number of attempts in the log file)"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub health_max_log_count: ::std::option::Option<i64>,
    #[doc = "HealthMaxLogSize set maximum length in characters of stored HealthCheck log.\n('0' value means an infinite log length)"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub health_max_log_size: ::std::option::Option<i64>,
    #[doc = "HealthOnFailure set the action to take once the container turns unhealthy."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub health_on_failure: ::std::option::Option<::std::string::String>,
    #[doc = "HealthRetries set the number of retries allowed before a healthcheck is considered to be unhealthy."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub health_retries: ::std::option::Option<i64>,
    #[doc = "HealthStartPeriod set the initialization time needed for a container to bootstrap."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub health_start_period: ::std::option::Option<::std::string::String>,
    #[doc = "HealthStartupCmd set a startup healthcheck command for the container."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub health_startup_cmd: ::std::option::Option<::std::string::String>,
    #[doc = "HealthStartupInterval set an interval for the startup healthcheck.\nChanging this setting resets the timer, depending on the state of the container."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub health_startup_interval: ::std::option::Option<::std::string::String>,
    #[doc = "HealthStartupRetries set the maximum number of retries before the startup healthcheck will restart the container."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub health_startup_retries: ::std::option::Option<i64>,
    #[doc = "HealthStartupSuccess set the number of consecutive successes before the startup healthcheck is marked as successful\nand the normal healthcheck begins (0 indicates any success will start the regular healthcheck)"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub health_startup_success: ::std::option::Option<i64>,
    #[doc = "HealthStartupTimeout set the maximum amount of time that the startup healthcheck may take before it is considered failed."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub health_startup_timeout: ::std::option::Option<::std::string::String>,
    #[doc = "HealthTimeout set the maximum time allowed to complete the healthcheck before an interval is considered failed."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub health_timeout: ::std::option::Option<::std::string::String>,
    #[doc = "Hugetlb limits (in bytes). Default to reservation limits if supported."]
    #[serde(
        rename = "hugepageLimits",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub hugepage_limits: ::std::vec::Vec<LinuxHugepageLimit>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub memory: ::std::option::Option<LinuxMemory>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub network: ::std::option::Option<LinuxNetwork>,
    #[doc = "Disable healthchecks on container."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub no_healthcheck: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub pids: ::std::option::Option<LinuxPids>,
    #[doc = "Rdma resource restriction configuration.\nLimits are a set of key value pairs that define RDMA resource limits,\nwhere the key is device name and value is resource limits."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub rdma: ::std::collections::HashMap<::std::string::String, LinuxRdma>,
    #[doc = "Unified resources."]
    #[serde(
        deserialize_with = "null_default",
        default,
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub unified: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
}
#[doc = "`UpdateHealthCheckConfig`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct UpdateHealthCheckConfig {
    #[doc = "HealthCmd set a healthcheck command for the container. ('none' disables the existing healthcheck)"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub health_cmd: ::std::option::Option<::std::string::String>,
    #[doc = "HealthInterval set an interval for the healthcheck.\n(a value of disable results in no automatic timer setup) Changing this setting resets timer."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub health_interval: ::std::option::Option<::std::string::String>,
    #[doc = "HealthLogDestination set the destination of the HealthCheck log.\nDirectory path, local or events_logger (local use container state file)\nWarning: Changing this setting may cause the loss of previous logs!"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub health_log_destination: ::std::option::Option<::std::string::String>,
    #[doc = "HealthMaxLogCount set maximum number of attempts in the HealthCheck log file.\n('0' value means an infinite number of attempts in the log file)"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub health_max_log_count: ::std::option::Option<i64>,
    #[doc = "HealthMaxLogSize set maximum length in characters of stored HealthCheck log.\n('0' value means an infinite log length)"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub health_max_log_size: ::std::option::Option<i64>,
    #[doc = "HealthOnFailure set the action to take once the container turns unhealthy."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub health_on_failure: ::std::option::Option<::std::string::String>,
    #[doc = "HealthRetries set the number of retries allowed before a healthcheck is considered to be unhealthy."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub health_retries: ::std::option::Option<i64>,
    #[doc = "HealthStartPeriod set the initialization time needed for a container to bootstrap."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub health_start_period: ::std::option::Option<::std::string::String>,
    #[doc = "HealthStartupCmd set a startup healthcheck command for the container."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub health_startup_cmd: ::std::option::Option<::std::string::String>,
    #[doc = "HealthStartupInterval set an interval for the startup healthcheck.\nChanging this setting resets the timer, depending on the state of the container."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub health_startup_interval: ::std::option::Option<::std::string::String>,
    #[doc = "HealthStartupRetries set the maximum number of retries before the startup healthcheck will restart the container."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub health_startup_retries: ::std::option::Option<i64>,
    #[doc = "HealthStartupSuccess set the number of consecutive successes before the startup healthcheck is marked as successful\nand the normal healthcheck begins (0 indicates any success will start the regular healthcheck)"]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub health_startup_success: ::std::option::Option<i64>,
    #[doc = "HealthStartupTimeout set the maximum amount of time that the startup healthcheck may take before it is considered failed."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub health_startup_timeout: ::std::option::Option<::std::string::String>,
    #[doc = "HealthTimeout set the maximum time allowed to complete the healthcheck before an interval is considered failed."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub health_timeout: ::std::option::Option<::std::string::String>,
    #[doc = "Disable healthchecks on container."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub no_healthcheck: ::std::option::Option<bool>,
}
#[doc = "UsageData Usage details about the volume. This information is used by the\n`GET /system/df` endpoint, and omitted in other endpoints."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct UsageData {
    #[doc = "The number of containers referencing this volume. This field\nis set to `-1` if the reference-count is not available."]
    #[serde(rename = "RefCount")]
    pub ref_count: i64,
    #[doc = "Amount of disk space used by the volume (in bytes). This information\nis only available for volumes created with the `\"local\"` volume\ndriver. For volumes created with other volume drivers, this field\nis set to `-1` (\"not available\")"]
    #[serde(rename = "Size")]
    pub size: i64,
}
#[doc = "`UsernsMode`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
#[serde(transparent)]
pub struct UsernsMode(pub ::std::string::String);
impl ::std::ops::Deref for UsernsMode {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<UsernsMode> for ::std::string::String {
    fn from(value: UsernsMode) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for UsernsMode {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::std::fmt::Display for UsernsMode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
impl ::std::str::FromStr for UsernsMode {
    type Err = ::std::convert::Infallible;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.to_string()))
    }
}
#[doc = "`UtsMode`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
#[serde(transparent)]
pub struct UtsMode(pub ::std::string::String);
impl ::std::ops::Deref for UtsMode {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<UtsMode> for ::std::string::String {
    fn from(value: UtsMode) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for UtsMode {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::std::fmt::Display for UtsMode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
impl ::std::str::FromStr for UtsMode {
    type Err = ::std::convert::Infallible;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.to_string()))
    }
}
#[doc = "`Version`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct Version {
    #[serde(
        rename = "Index",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub index: ::std::option::Option<i64>,
}
#[doc = "Volume volume"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct Volume {
    #[serde(
        rename = "ClusterVolume",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cluster_volume: ::std::option::Option<ClusterVolume>,
    #[doc = "Date/Time the volume was created."]
    #[serde(
        rename = "CreatedAt",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub created_at: ::std::option::Option<::std::string::String>,
    #[doc = "Name of the volume driver used by the volume."]
    #[serde(rename = "Driver")]
    pub driver: ::std::string::String,
    #[doc = "User-defined key/value metadata."]
    #[serde(deserialize_with = "null_default", rename = "Labels")]
    pub labels: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "Mount path of the volume on the host."]
    #[serde(rename = "Mountpoint")]
    pub mountpoint: ::std::string::String,
    #[doc = "Name of the volume."]
    #[serde(rename = "Name")]
    pub name: ::std::string::String,
    #[doc = "The driver specific options used when creating the volume."]
    #[serde(deserialize_with = "null_default", rename = "Options")]
    pub options: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "The level at which the volume exists. Either `global` for cluster-wide,\nor `local` for machine level."]
    #[serde(rename = "Scope")]
    pub scope: ::std::string::String,
    #[doc = "Low-level details about the volume, provided by the volume driver.\nDetails are returned as a map with key/value pairs:\n`{\"key\":\"value\",\"key2\":\"value2\"}`.\n\nThe `Status` field is optional, and is omitted if the volume driver\ndoes not support this feature."]
    #[serde(
        rename = "Status",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::serde_json::Map::is_empty"
    )]
    pub status: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    #[serde(
        rename = "UsageData",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub usage_data: ::std::option::Option<UsageData>,
}
#[doc = "`VolumeConfigResponse`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct VolumeConfigResponse {
    #[doc = "Anonymous indicates that the volume was created as an anonymous\nvolume for a specific container, and will be removed when any\ncontainer using it is removed."]
    #[serde(
        rename = "Anonymous",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub anonymous: ::std::option::Option<bool>,
    #[doc = "CreatedAt is the date and time the volume was created at. This is not\nstored for older Libpod volumes; if so, it will be omitted."]
    #[serde(
        rename = "CreatedAt",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub created_at: ::std::option::Option<::std::string::String>,
    #[doc = "Driver is the driver used to create the volume.\nIf set to \"local\" or \"\", the Local driver (Podman built-in code) is\nused to service the volume; otherwise, a volume plugin with the given\nname is used to mount and manage the volume."]
    #[serde(
        rename = "Driver",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub driver: ::std::option::Option<::std::string::String>,
    #[doc = "GID is the GID that the volume was created with."]
    #[serde(rename = "GID", skip_serializing_if = "::std::option::Option::is_none")]
    pub gid: ::std::option::Option<i64>,
    #[doc = "Labels includes the volume's configured labels, key:value pairs that\ncan be passed during volume creation to provide information for third\nparty tools."]
    #[serde(
        rename = "Labels",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub labels: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "LockNumber is the number of the volume's Libpod lock."]
    #[serde(
        rename = "LockNumber",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub lock_number: ::std::option::Option<i64>,
    #[doc = "MountCount is the number of times this volume has been mounted."]
    #[serde(
        rename = "MountCount",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub mount_count: ::std::option::Option<i64>,
    #[doc = "Mountpoint is the path on the host where the volume is mounted."]
    #[serde(
        rename = "Mountpoint",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub mountpoint: ::std::option::Option<::std::string::String>,
    #[doc = "Name is the name of the volume."]
    #[serde(
        rename = "Name",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
    #[doc = "NeedsChown indicates that the next time the volume is mounted into\na container, the container will chown the volume to the container process\nUID/GID."]
    #[serde(
        rename = "NeedsChown",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub needs_chown: ::std::option::Option<bool>,
    #[doc = "NeedsCopyUp indicates that the next time the volume is mounted into"]
    #[serde(
        rename = "NeedsCopyUp",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub needs_copy_up: ::std::option::Option<bool>,
    #[doc = "Options is a set of options that were used when creating the volume.\nFor the Local driver, these are mount options that will be used to\ndetermine how a local filesystem is mounted; they are handled as\nparameters to Mount in a manner described in the volume create\nmanpage.\nFor non-local drivers, these are passed as-is to the volume plugin."]
    #[serde(
        rename = "Options",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub options: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "Scope is unused and provided solely for Docker compatibility. It is\nunconditionally set to \"local\"."]
    #[serde(
        rename = "Scope",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub scope: ::std::option::Option<::std::string::String>,
    #[doc = "Status is used to return information on the volume's current state,\nif the volume was created using a volume plugin (uses a Driver that\nis not the local driver).\nStatus is provided to us by an external program, so no guarantees are\nmade about its format or contents. Further, it is an optional field,\nso it may not be set even in cases where a volume plugin is in use."]
    #[serde(
        rename = "Status",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::serde_json::Map::is_empty"
    )]
    pub status: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    #[doc = "StorageID is the ID of the container backing the volume in c/storage.\nOnly used with Image Volumes."]
    #[serde(
        rename = "StorageID",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub storage_id: ::std::option::Option<::std::string::String>,
    #[doc = "Timeout is the specified driver timeout if given"]
    #[serde(
        rename = "Timeout",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub timeout: ::std::option::Option<i64>,
    #[doc = "UID is the UID that the volume was created with."]
    #[serde(rename = "UID", skip_serializing_if = "::std::option::Option::is_none")]
    pub uid: ::std::option::Option<i64>,
}
#[doc = "Details for creating a volume"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct VolumeCreate {
    #[doc = "Name of the volume driver to use."]
    #[serde(rename = "Driver")]
    pub driver: ::std::string::String,
    #[doc = "A mapping of driver options and values. These options are\npassed directly to the driver and are driver specific."]
    #[serde(deserialize_with = "null_default", rename = "DriverOpts")]
    pub driver_opts: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "User-defined key/value metadata."]
    #[serde(deserialize_with = "null_default", rename = "Labels")]
    pub labels: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "The new volume's name. If not specified, Docker generates a name."]
    #[serde(rename = "Name")]
    pub name: ::std::string::String,
}
#[doc = "`VolumeCreateOptions`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct VolumeCreateOptions {
    #[doc = "Volume driver to use"]
    #[serde(
        rename = "Driver",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub driver: ::std::option::Option<::std::string::String>,
    #[doc = "Ignore existing volumes"]
    #[serde(
        rename = "IgnoreIfExists",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub ignore_if_exists: ::std::option::Option<bool>,
    #[doc = "User-defined key/value metadata. Provided for compatibility"]
    #[serde(
        rename = "Label",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub label: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "User-defined key/value metadata. Preferred field, will override Label"]
    #[serde(
        rename = "Labels",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub labels: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "New volume's name. Can be left blank"]
    #[serde(
        rename = "Name",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub name: ::std::option::Option<::std::string::String>,
    #[doc = "Mapping of driver options and values."]
    #[serde(
        rename = "Options",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub options: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
}
#[doc = "`VolumeOptions`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct VolumeOptions {
    #[serde(
        rename = "DriverConfig",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub driver_config: ::std::option::Option<Driver>,
    #[serde(
        rename = "Labels",
        default,
        deserialize_with = "null_default",
        skip_serializing_if = "::std::collections::HashMap::is_empty"
    )]
    pub labels: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(
        rename = "NoCopy",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub no_copy: ::std::option::Option<bool>,
    #[serde(
        rename = "Subpath",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub subpath: ::std::option::Option<::std::string::String>,
}
#[doc = "`VolumeRmReport`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct VolumeRmReport {
    #[serde(rename = "Err", skip_serializing_if = "::std::option::Option::is_none")]
    pub err: ::std::option::Option<::std::string::String>,
    #[serde(rename = "Id", skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
}
#[doc = "WaitExitError container waiting error, if any"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct WaitExitError {
    #[doc = "Details of an error"]
    #[serde(
        rename = "Message",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub message: ::std::option::Option<::std::string::String>,
}
#[doc = "OK response to ContainerWait operation"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct WaitResponse {
    #[serde(
        rename = "Error",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub error: ::std::option::Option<WaitExitError>,
    #[doc = "Exit code of the container"]
    #[serde(rename = "StatusCode")]
    pub status_code: i64,
}
#[doc = "WeightDevice is a structure that holds device:weight pair"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct WeightDevice {
    #[serde(
        rename = "Path",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub path: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "Weight",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub weight: ::std::option::Option<i64>,
}
