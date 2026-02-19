pub use root::*;

const _: () = ::planus::check_version_compatibility("planus-1.3.0");

/// The root namespace
///
/// Generated from these locations:
/// * File `fbs`
#[no_implicit_prelude]
#[allow(clippy::needless_lifetimes)]
mod root {
    /// The table `RootValue`
    ///
    /// Generated from these locations:
    /// * Table `RootValue` in the file `fbs:1`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct RootValue {
        /// The field `type_one` in the table `RootValue`
        pub type_one: ::planus::alloc::vec::Vec<self::RootType>,
    }

    #[allow(clippy::derivable_impls)]
    impl ::core::default::Default for RootValue {
        fn default() -> Self {
            Self {
                type_one: ::core::default::Default::default(),
            }
        }
    }

    impl RootValue {
        /// Creates a [RootValueBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> RootValueBuilder<()> {
            RootValueBuilder(())
        }

        #[allow(clippy::too_many_arguments)]
        pub fn create(
            builder: &mut ::planus::Builder,
            field_type_one: impl ::planus::WriteAsUnionVector<self::RootType>,
        ) -> ::planus::Offset<Self> {
            let prepared_type_one = field_type_one.prepare(builder);

            let mut table_writer: ::planus::table_writer::TableWriter<8> =
                ::core::default::Default::default();
            table_writer.write_entry::<::planus::Offset<[u8]>>(0);
            table_writer.write_entry::<::planus::Offset<[::planus::Offset<self::RootType>]>>(1);

            unsafe {
                table_writer.finish(builder, |object_writer| {
                    object_writer.write::<_, _, 4>(&prepared_type_one.tags_offset());
                    object_writer.write::<_, _, 4>(&prepared_type_one.values_offset());
                });
            }
            builder.current_offset()
        }
    }

    impl ::planus::WriteAs<::planus::Offset<RootValue>> for RootValue {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<RootValue> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<RootValue>> for RootValue {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<RootValue>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<RootValue> for RootValue {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<RootValue> {
            RootValue::create(builder, &self.type_one)
        }
    }

    /// Builder for serializing an instance of the [RootValue] type.
    ///
    /// Can be created using the [RootValue::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct RootValueBuilder<State>(State);

    impl RootValueBuilder<()> {
        /// Setter for the [`type_one` field](RootValue#structfield.type_one).
        #[inline]
        #[allow(clippy::type_complexity)]
        pub fn type_one<T0>(self, value: T0) -> RootValueBuilder<(T0,)>
        where
            T0: ::planus::WriteAsUnionVector<self::RootType>,
        {
            RootValueBuilder((value,))
        }
    }

    impl<T0> RootValueBuilder<(T0,)> {
        /// Finish writing the builder to get an [Offset](::planus::Offset) to a serialized [RootValue].
        #[inline]
        pub fn finish(self, builder: &mut ::planus::Builder) -> ::planus::Offset<RootValue>
        where
            Self: ::planus::WriteAsOffset<RootValue>,
        {
            ::planus::WriteAsOffset::prepare(&self, builder)
        }
    }

    impl<T0: ::planus::WriteAsUnionVector<self::RootType>>
        ::planus::WriteAs<::planus::Offset<RootValue>> for RootValueBuilder<(T0,)>
    {
        type Prepared = ::planus::Offset<RootValue>;

        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<RootValue> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl<T0: ::planus::WriteAsUnionVector<self::RootType>>
        ::planus::WriteAsOptional<::planus::Offset<RootValue>> for RootValueBuilder<(T0,)>
    {
        type Prepared = ::planus::Offset<RootValue>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<RootValue>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl<T0: ::planus::WriteAsUnionVector<self::RootType>> ::planus::WriteAsOffset<RootValue>
        for RootValueBuilder<(T0,)>
    {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<RootValue> {
            let (v0,) = &self.0;
            RootValue::create(builder, v0)
        }
    }

    /// Reference to a deserialized [RootValue].
    #[derive(Copy, Clone)]
    pub struct RootValueRef<'a>(#[allow(dead_code)] ::planus::table_reader::Table<'a>);

    impl<'a> RootValueRef<'a> {
        /// Getter for the [`type_one` field](RootValue#structfield.type_one).
        #[inline]
        pub fn type_one(
            &self,
        ) -> ::planus::Result<::planus::UnionVector<'a, self::RootTypeRef<'a>>> {
            self.0
                .access_union_vector_required(0, "RootValue", "type_one")
        }
    }

    impl<'a> ::core::fmt::Debug for RootValueRef<'a> {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            let mut f = f.debug_struct("RootValueRef");
            f.field("type_one", &self.type_one());
            f.finish()
        }
    }

    impl<'a> ::core::convert::TryFrom<RootValueRef<'a>> for RootValue {
        type Error = ::planus::Error;

        #[allow(unreachable_code)]
        fn try_from(value: RootValueRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(Self {
                type_one: value.type_one()?.to_vec()?,
            })
        }
    }

    impl<'a> ::planus::TableRead<'a> for RootValueRef<'a> {
        #[inline]
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            ::core::result::Result::Ok(Self(::planus::table_reader::Table::from_buffer(
                buffer, offset,
            )?))
        }
    }

    impl<'a> ::planus::VectorReadInner<'a> for RootValueRef<'a> {
        type Error = ::planus::Error;
        const STRIDE: usize = 4;

        unsafe fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(buffer, offset).map_err(|error_kind| {
                error_kind.with_error_location("[RootValueRef]", "get", buffer.offset_from_start)
            })
        }
    }

    /// # Safety
    /// The planus compiler generates implementations that initialize
    /// the bytes in `write_values`.
    unsafe impl ::planus::VectorWrite<::planus::Offset<RootValue>> for RootValue {
        type Value = ::planus::Offset<RootValue>;
        const STRIDE: usize = 4;
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> Self::Value {
            ::planus::WriteAs::prepare(self, builder)
        }

        #[inline]
        unsafe fn write_values(
            values: &[::planus::Offset<RootValue>],
            bytes: *mut ::core::mem::MaybeUninit<u8>,
            buffer_position: u32,
        ) {
            let bytes = bytes as *mut [::core::mem::MaybeUninit<u8>; 4];
            for (i, v) in ::core::iter::Iterator::enumerate(values.iter()) {
                ::planus::WriteAsPrimitive::write(
                    v,
                    ::planus::Cursor::new(unsafe { &mut *bytes.add(i) }),
                    buffer_position - (Self::STRIDE * i) as u32,
                );
            }
        }
    }

    impl<'a> ::planus::ReadAsRoot<'a> for RootValueRef<'a> {
        fn read_as_root(slice: &'a [u8]) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(
                ::planus::SliceWithStartOffset {
                    buffer: slice,
                    offset_from_start: 0,
                },
                0,
            )
            .map_err(|error_kind| {
                error_kind.with_error_location("[RootValueRef]", "read_as_root", 0)
            })
        }
    }

    /// The union `RootType`
    ///
    /// Generated from these locations:
    /// * Union `RootType` in the file `fbs:2`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub enum RootType {
        /// The variant of type `ComRespValue` in the union `RootType`
        ComRespValue(::planus::alloc::boxed::Box<self::ComRespValue>),

        /// The variant of type `ComRecvValue` in the union `RootType`
        ComRecvValue(::planus::alloc::boxed::Box<self::ComRecvValue>),
    }

    impl RootType {
        /// Creates a [RootTypeBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> RootTypeBuilder<::planus::Uninitialized> {
            RootTypeBuilder(::planus::Uninitialized)
        }

        #[inline]
        pub fn create_com_resp_value(
            builder: &mut ::planus::Builder,
            value: impl ::planus::WriteAsOffset<self::ComRespValue>,
        ) -> ::planus::UnionOffset<Self> {
            ::planus::UnionOffset::new(1, value.prepare(builder).downcast())
        }

        #[inline]
        pub fn create_com_recv_value(
            builder: &mut ::planus::Builder,
            value: impl ::planus::WriteAsOffset<self::ComRecvValue>,
        ) -> ::planus::UnionOffset<Self> {
            ::planus::UnionOffset::new(2, value.prepare(builder).downcast())
        }
    }

    impl ::planus::WriteAsUnion<RootType> for RootType {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::UnionOffset<Self> {
            match self {
                Self::ComRespValue(value) => Self::create_com_resp_value(builder, value),
                Self::ComRecvValue(value) => Self::create_com_recv_value(builder, value),
            }
        }
    }

    impl ::planus::WriteAsOptionalUnion<RootType> for RootType {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::UnionOffset<Self>> {
            ::core::option::Option::Some(::planus::WriteAsUnion::prepare(self, builder))
        }
    }

    /// Builder for serializing an instance of the [RootType] type.
    ///
    /// Can be created using the [RootType::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct RootTypeBuilder<T>(T);

    impl RootTypeBuilder<::planus::Uninitialized> {
        /// Creates an instance of the [`ComRespValue` variant](RootType#variant.ComRespValue).
        #[inline]
        pub fn com_resp_value<T>(self, value: T) -> RootTypeBuilder<::planus::Initialized<1, T>>
        where
            T: ::planus::WriteAsOffset<self::ComRespValue>,
        {
            RootTypeBuilder(::planus::Initialized(value))
        }

        /// Creates an instance of the [`ComRecvValue` variant](RootType#variant.ComRecvValue).
        #[inline]
        pub fn com_recv_value<T>(self, value: T) -> RootTypeBuilder<::planus::Initialized<2, T>>
        where
            T: ::planus::WriteAsOffset<self::ComRecvValue>,
        {
            RootTypeBuilder(::planus::Initialized(value))
        }
    }

    impl<const N: u8, T> RootTypeBuilder<::planus::Initialized<N, T>> {
        /// Finish writing the builder to get an [UnionOffset](::planus::UnionOffset) to a serialized [RootType].
        #[inline]
        pub fn finish(self, builder: &mut ::planus::Builder) -> ::planus::UnionOffset<RootType>
        where
            Self: ::planus::WriteAsUnion<RootType>,
        {
            ::planus::WriteAsUnion::prepare(&self, builder)
        }
    }

    impl<T> ::planus::WriteAsUnion<RootType> for RootTypeBuilder<::planus::Initialized<1, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRespValue>,
    {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::UnionOffset<RootType> {
            ::planus::UnionOffset::new(1, (self.0).0.prepare(builder).downcast())
        }
    }

    impl<T> ::planus::WriteAsOptionalUnion<RootType> for RootTypeBuilder<::planus::Initialized<1, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRespValue>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::UnionOffset<RootType>> {
            ::core::option::Option::Some(::planus::WriteAsUnion::prepare(self, builder))
        }
    }
    impl<T> ::planus::WriteAsUnion<RootType> for RootTypeBuilder<::planus::Initialized<2, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRecvValue>,
    {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::UnionOffset<RootType> {
            ::planus::UnionOffset::new(2, (self.0).0.prepare(builder).downcast())
        }
    }

    impl<T> ::planus::WriteAsOptionalUnion<RootType> for RootTypeBuilder<::planus::Initialized<2, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRecvValue>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::UnionOffset<RootType>> {
            ::core::option::Option::Some(::planus::WriteAsUnion::prepare(self, builder))
        }
    }

    /// Reference to a deserialized [RootType].
    #[derive(Copy, Clone, Debug)]
    pub enum RootTypeRef<'a> {
        ComRespValue(self::ComRespValueRef<'a>),
        ComRecvValue(self::ComRecvValueRef<'a>),
    }

    impl<'a> ::core::convert::TryFrom<RootTypeRef<'a>> for RootType {
        type Error = ::planus::Error;

        fn try_from(value: RootTypeRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(match value {
                RootTypeRef::ComRespValue(value) => Self::ComRespValue(
                    ::planus::alloc::boxed::Box::new(::core::convert::TryFrom::try_from(value)?),
                ),

                RootTypeRef::ComRecvValue(value) => Self::ComRecvValue(
                    ::planus::alloc::boxed::Box::new(::core::convert::TryFrom::try_from(value)?),
                ),
            })
        }
    }

    impl<'a> ::planus::TableReadUnion<'a> for RootTypeRef<'a> {
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            tag: u8,
            field_offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            match tag {
                1 => ::core::result::Result::Ok(Self::ComRespValue(
                    ::planus::TableRead::from_buffer(buffer, field_offset)?,
                )),
                2 => ::core::result::Result::Ok(Self::ComRecvValue(
                    ::planus::TableRead::from_buffer(buffer, field_offset)?,
                )),
                _ => ::core::result::Result::Err(::planus::errors::ErrorKind::UnknownUnionTag {
                    tag,
                }),
            }
        }
    }

    impl<'a> ::planus::VectorReadUnion<'a> for RootTypeRef<'a> {
        const VECTOR_NAME: &'static str = "[RootTypeRef]";
    }

    /// The table `Process`
    ///
    /// Generated from these locations:
    /// * Table `Process` in the file `fbs:3`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct Process {
        /// The field `taskd_one` in the table `Process`
        pub taskd_one: ::planus::alloc::vec::Vec<u64>,
        /// The field `pid_one` in the table `Process`
        pub pid_one: ::planus::alloc::vec::Vec<i32>,
        /// The field `ppid_one` in the table `Process`
        pub ppid_one: ::planus::alloc::vec::Vec<i32>,
        /// The field `ctime_one` in the table `Process`
        pub ctime_one: ::planus::alloc::vec::Vec<u64>,
        /// The field `name_maybe_one` in the table `Process`
        pub name_maybe_one: ::planus::alloc::vec::Vec<::planus::alloc::string::String>,
    }

    #[allow(clippy::derivable_impls)]
    impl ::core::default::Default for Process {
        fn default() -> Self {
            Self {
                taskd_one: ::core::default::Default::default(),
                pid_one: ::core::default::Default::default(),
                ppid_one: ::core::default::Default::default(),
                ctime_one: ::core::default::Default::default(),
                name_maybe_one: ::core::default::Default::default(),
            }
        }
    }

    impl Process {
        /// Creates a [ProcessBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> ProcessBuilder<()> {
            ProcessBuilder(())
        }

        #[allow(clippy::too_many_arguments)]
        pub fn create(
            builder: &mut ::planus::Builder,
            field_taskd_one: impl ::planus::WriteAs<::planus::Offset<[u64]>>,
            field_pid_one: impl ::planus::WriteAs<::planus::Offset<[i32]>>,
            field_ppid_one: impl ::planus::WriteAs<::planus::Offset<[i32]>>,
            field_ctime_one: impl ::planus::WriteAs<::planus::Offset<[u64]>>,
            field_name_maybe_one: impl ::planus::WriteAs<::planus::Offset<[::planus::Offset<str>]>>,
        ) -> ::planus::Offset<Self> {
            let prepared_taskd_one = field_taskd_one.prepare(builder);
            let prepared_pid_one = field_pid_one.prepare(builder);
            let prepared_ppid_one = field_ppid_one.prepare(builder);
            let prepared_ctime_one = field_ctime_one.prepare(builder);
            let prepared_name_maybe_one = field_name_maybe_one.prepare(builder);

            let mut table_writer: ::planus::table_writer::TableWriter<14> =
                ::core::default::Default::default();
            table_writer.write_entry::<::planus::Offset<[u64]>>(0);
            table_writer.write_entry::<::planus::Offset<[i32]>>(1);
            table_writer.write_entry::<::planus::Offset<[i32]>>(2);
            table_writer.write_entry::<::planus::Offset<[u64]>>(3);
            table_writer.write_entry::<::planus::Offset<[::planus::Offset<str>]>>(4);

            unsafe {
                table_writer.finish(builder, |object_writer| {
                    object_writer.write::<_, _, 4>(&prepared_taskd_one);
                    object_writer.write::<_, _, 4>(&prepared_pid_one);
                    object_writer.write::<_, _, 4>(&prepared_ppid_one);
                    object_writer.write::<_, _, 4>(&prepared_ctime_one);
                    object_writer.write::<_, _, 4>(&prepared_name_maybe_one);
                });
            }
            builder.current_offset()
        }
    }

    impl ::planus::WriteAs<::planus::Offset<Process>> for Process {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<Process> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<Process>> for Process {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<Process>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<Process> for Process {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<Process> {
            Process::create(
                builder,
                &self.taskd_one,
                &self.pid_one,
                &self.ppid_one,
                &self.ctime_one,
                &self.name_maybe_one,
            )
        }
    }

    /// Builder for serializing an instance of the [Process] type.
    ///
    /// Can be created using the [Process::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct ProcessBuilder<State>(State);

    impl ProcessBuilder<()> {
        /// Setter for the [`taskd_one` field](Process#structfield.taskd_one).
        #[inline]
        #[allow(clippy::type_complexity)]
        pub fn taskd_one<T0>(self, value: T0) -> ProcessBuilder<(T0,)>
        where
            T0: ::planus::WriteAs<::planus::Offset<[u64]>>,
        {
            ProcessBuilder((value,))
        }
    }

    impl<T0> ProcessBuilder<(T0,)> {
        /// Setter for the [`pid_one` field](Process#structfield.pid_one).
        #[inline]
        #[allow(clippy::type_complexity)]
        pub fn pid_one<T1>(self, value: T1) -> ProcessBuilder<(T0, T1)>
        where
            T1: ::planus::WriteAs<::planus::Offset<[i32]>>,
        {
            let (v0,) = self.0;
            ProcessBuilder((v0, value))
        }
    }

    impl<T0, T1> ProcessBuilder<(T0, T1)> {
        /// Setter for the [`ppid_one` field](Process#structfield.ppid_one).
        #[inline]
        #[allow(clippy::type_complexity)]
        pub fn ppid_one<T2>(self, value: T2) -> ProcessBuilder<(T0, T1, T2)>
        where
            T2: ::planus::WriteAs<::planus::Offset<[i32]>>,
        {
            let (v0, v1) = self.0;
            ProcessBuilder((v0, v1, value))
        }
    }

    impl<T0, T1, T2> ProcessBuilder<(T0, T1, T2)> {
        /// Setter for the [`ctime_one` field](Process#structfield.ctime_one).
        #[inline]
        #[allow(clippy::type_complexity)]
        pub fn ctime_one<T3>(self, value: T3) -> ProcessBuilder<(T0, T1, T2, T3)>
        where
            T3: ::planus::WriteAs<::planus::Offset<[u64]>>,
        {
            let (v0, v1, v2) = self.0;
            ProcessBuilder((v0, v1, v2, value))
        }
    }

    impl<T0, T1, T2, T3> ProcessBuilder<(T0, T1, T2, T3)> {
        /// Setter for the [`name_maybe_one` field](Process#structfield.name_maybe_one).
        #[inline]
        #[allow(clippy::type_complexity)]
        pub fn name_maybe_one<T4>(self, value: T4) -> ProcessBuilder<(T0, T1, T2, T3, T4)>
        where
            T4: ::planus::WriteAs<::planus::Offset<[::planus::Offset<str>]>>,
        {
            let (v0, v1, v2, v3) = self.0;
            ProcessBuilder((v0, v1, v2, v3, value))
        }
    }

    impl<T0, T1, T2, T3, T4> ProcessBuilder<(T0, T1, T2, T3, T4)> {
        /// Finish writing the builder to get an [Offset](::planus::Offset) to a serialized [Process].
        #[inline]
        pub fn finish(self, builder: &mut ::planus::Builder) -> ::planus::Offset<Process>
        where
            Self: ::planus::WriteAsOffset<Process>,
        {
            ::planus::WriteAsOffset::prepare(&self, builder)
        }
    }

    impl<
            T0: ::planus::WriteAs<::planus::Offset<[u64]>>,
            T1: ::planus::WriteAs<::planus::Offset<[i32]>>,
            T2: ::planus::WriteAs<::planus::Offset<[i32]>>,
            T3: ::planus::WriteAs<::planus::Offset<[u64]>>,
            T4: ::planus::WriteAs<::planus::Offset<[::planus::Offset<str>]>>,
        > ::planus::WriteAs<::planus::Offset<Process>> for ProcessBuilder<(T0, T1, T2, T3, T4)>
    {
        type Prepared = ::planus::Offset<Process>;

        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<Process> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl<
            T0: ::planus::WriteAs<::planus::Offset<[u64]>>,
            T1: ::planus::WriteAs<::planus::Offset<[i32]>>,
            T2: ::planus::WriteAs<::planus::Offset<[i32]>>,
            T3: ::planus::WriteAs<::planus::Offset<[u64]>>,
            T4: ::planus::WriteAs<::planus::Offset<[::planus::Offset<str>]>>,
        > ::planus::WriteAsOptional<::planus::Offset<Process>>
        for ProcessBuilder<(T0, T1, T2, T3, T4)>
    {
        type Prepared = ::planus::Offset<Process>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<Process>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl<
            T0: ::planus::WriteAs<::planus::Offset<[u64]>>,
            T1: ::planus::WriteAs<::planus::Offset<[i32]>>,
            T2: ::planus::WriteAs<::planus::Offset<[i32]>>,
            T3: ::planus::WriteAs<::planus::Offset<[u64]>>,
            T4: ::planus::WriteAs<::planus::Offset<[::planus::Offset<str>]>>,
        > ::planus::WriteAsOffset<Process> for ProcessBuilder<(T0, T1, T2, T3, T4)>
    {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<Process> {
            let (v0, v1, v2, v3, v4) = &self.0;
            Process::create(builder, v0, v1, v2, v3, v4)
        }
    }

    /// Reference to a deserialized [Process].
    #[derive(Copy, Clone)]
    pub struct ProcessRef<'a>(#[allow(dead_code)] ::planus::table_reader::Table<'a>);

    impl<'a> ProcessRef<'a> {
        /// Getter for the [`taskd_one` field](Process#structfield.taskd_one).
        #[inline]
        pub fn taskd_one(&self) -> ::planus::Result<::planus::Vector<'a, u64>> {
            self.0.access_required(0, "Process", "taskd_one")
        }

        /// Getter for the [`pid_one` field](Process#structfield.pid_one).
        #[inline]
        pub fn pid_one(&self) -> ::planus::Result<::planus::Vector<'a, i32>> {
            self.0.access_required(1, "Process", "pid_one")
        }

        /// Getter for the [`ppid_one` field](Process#structfield.ppid_one).
        #[inline]
        pub fn ppid_one(&self) -> ::planus::Result<::planus::Vector<'a, i32>> {
            self.0.access_required(2, "Process", "ppid_one")
        }

        /// Getter for the [`ctime_one` field](Process#structfield.ctime_one).
        #[inline]
        pub fn ctime_one(&self) -> ::planus::Result<::planus::Vector<'a, u64>> {
            self.0.access_required(3, "Process", "ctime_one")
        }

        /// Getter for the [`name_maybe_one` field](Process#structfield.name_maybe_one).
        #[inline]
        pub fn name_maybe_one(
            &self,
        ) -> ::planus::Result<::planus::Vector<'a, ::planus::Result<&'a ::core::primitive::str>>>
        {
            self.0.access_required(4, "Process", "name_maybe_one")
        }
    }

    impl<'a> ::core::fmt::Debug for ProcessRef<'a> {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            let mut f = f.debug_struct("ProcessRef");
            f.field("taskd_one", &self.taskd_one());
            f.field("pid_one", &self.pid_one());
            f.field("ppid_one", &self.ppid_one());
            f.field("ctime_one", &self.ctime_one());
            f.field("name_maybe_one", &self.name_maybe_one());
            f.finish()
        }
    }

    impl<'a> ::core::convert::TryFrom<ProcessRef<'a>> for Process {
        type Error = ::planus::Error;

        #[allow(unreachable_code)]
        fn try_from(value: ProcessRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(Self {
                taskd_one: value.taskd_one()?.to_vec()?,
                pid_one: value.pid_one()?.to_vec()?,
                ppid_one: value.ppid_one()?.to_vec()?,
                ctime_one: value.ctime_one()?.to_vec()?,
                name_maybe_one: value.name_maybe_one()?.to_vec_result()?,
            })
        }
    }

    impl<'a> ::planus::TableRead<'a> for ProcessRef<'a> {
        #[inline]
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            ::core::result::Result::Ok(Self(::planus::table_reader::Table::from_buffer(
                buffer, offset,
            )?))
        }
    }

    impl<'a> ::planus::VectorReadInner<'a> for ProcessRef<'a> {
        type Error = ::planus::Error;
        const STRIDE: usize = 4;

        unsafe fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(buffer, offset).map_err(|error_kind| {
                error_kind.with_error_location("[ProcessRef]", "get", buffer.offset_from_start)
            })
        }
    }

    /// # Safety
    /// The planus compiler generates implementations that initialize
    /// the bytes in `write_values`.
    unsafe impl ::planus::VectorWrite<::planus::Offset<Process>> for Process {
        type Value = ::planus::Offset<Process>;
        const STRIDE: usize = 4;
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> Self::Value {
            ::planus::WriteAs::prepare(self, builder)
        }

        #[inline]
        unsafe fn write_values(
            values: &[::planus::Offset<Process>],
            bytes: *mut ::core::mem::MaybeUninit<u8>,
            buffer_position: u32,
        ) {
            let bytes = bytes as *mut [::core::mem::MaybeUninit<u8>; 4];
            for (i, v) in ::core::iter::Iterator::enumerate(values.iter()) {
                ::planus::WriteAsPrimitive::write(
                    v,
                    ::planus::Cursor::new(unsafe { &mut *bytes.add(i) }),
                    buffer_position - (Self::STRIDE * i) as u32,
                );
            }
        }
    }

    impl<'a> ::planus::ReadAsRoot<'a> for ProcessRef<'a> {
        fn read_as_root(slice: &'a [u8]) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(
                ::planus::SliceWithStartOffset {
                    buffer: slice,
                    offset_from_start: 0,
                },
                0,
            )
            .map_err(|error_kind| error_kind.with_error_location("[ProcessRef]", "read_as_root", 0))
        }
    }

    /// The table `CommonMemoryRead`
    ///
    /// Generated from these locations:
    /// * Table `CommonMemoryRead` in the file `fbs:10`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct CommonMemoryRead {
        /// The field `address_one` in the table `CommonMemoryRead`
        pub address_one: ::planus::alloc::vec::Vec<u64>,
        /// The field `len_one` in the table `CommonMemoryRead`
        pub len_one: ::planus::alloc::vec::Vec<u64>,
    }

    #[allow(clippy::derivable_impls)]
    impl ::core::default::Default for CommonMemoryRead {
        fn default() -> Self {
            Self {
                address_one: ::core::default::Default::default(),
                len_one: ::core::default::Default::default(),
            }
        }
    }

    impl CommonMemoryRead {
        /// Creates a [CommonMemoryReadBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> CommonMemoryReadBuilder<()> {
            CommonMemoryReadBuilder(())
        }

        #[allow(clippy::too_many_arguments)]
        pub fn create(
            builder: &mut ::planus::Builder,
            field_address_one: impl ::planus::WriteAs<::planus::Offset<[u64]>>,
            field_len_one: impl ::planus::WriteAs<::planus::Offset<[u64]>>,
        ) -> ::planus::Offset<Self> {
            let prepared_address_one = field_address_one.prepare(builder);
            let prepared_len_one = field_len_one.prepare(builder);

            let mut table_writer: ::planus::table_writer::TableWriter<8> =
                ::core::default::Default::default();
            table_writer.write_entry::<::planus::Offset<[u64]>>(0);
            table_writer.write_entry::<::planus::Offset<[u64]>>(1);

            unsafe {
                table_writer.finish(builder, |object_writer| {
                    object_writer.write::<_, _, 4>(&prepared_address_one);
                    object_writer.write::<_, _, 4>(&prepared_len_one);
                });
            }
            builder.current_offset()
        }
    }

    impl ::planus::WriteAs<::planus::Offset<CommonMemoryRead>> for CommonMemoryRead {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<CommonMemoryRead> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<CommonMemoryRead>> for CommonMemoryRead {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<CommonMemoryRead>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<CommonMemoryRead> for CommonMemoryRead {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<CommonMemoryRead> {
            CommonMemoryRead::create(builder, &self.address_one, &self.len_one)
        }
    }

    /// Builder for serializing an instance of the [CommonMemoryRead] type.
    ///
    /// Can be created using the [CommonMemoryRead::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct CommonMemoryReadBuilder<State>(State);

    impl CommonMemoryReadBuilder<()> {
        /// Setter for the [`address_one` field](CommonMemoryRead#structfield.address_one).
        #[inline]
        #[allow(clippy::type_complexity)]
        pub fn address_one<T0>(self, value: T0) -> CommonMemoryReadBuilder<(T0,)>
        where
            T0: ::planus::WriteAs<::planus::Offset<[u64]>>,
        {
            CommonMemoryReadBuilder((value,))
        }
    }

    impl<T0> CommonMemoryReadBuilder<(T0,)> {
        /// Setter for the [`len_one` field](CommonMemoryRead#structfield.len_one).
        #[inline]
        #[allow(clippy::type_complexity)]
        pub fn len_one<T1>(self, value: T1) -> CommonMemoryReadBuilder<(T0, T1)>
        where
            T1: ::planus::WriteAs<::planus::Offset<[u64]>>,
        {
            let (v0,) = self.0;
            CommonMemoryReadBuilder((v0, value))
        }
    }

    impl<T0, T1> CommonMemoryReadBuilder<(T0, T1)> {
        /// Finish writing the builder to get an [Offset](::planus::Offset) to a serialized [CommonMemoryRead].
        #[inline]
        pub fn finish(self, builder: &mut ::planus::Builder) -> ::planus::Offset<CommonMemoryRead>
        where
            Self: ::planus::WriteAsOffset<CommonMemoryRead>,
        {
            ::planus::WriteAsOffset::prepare(&self, builder)
        }
    }

    impl<
            T0: ::planus::WriteAs<::planus::Offset<[u64]>>,
            T1: ::planus::WriteAs<::planus::Offset<[u64]>>,
        > ::planus::WriteAs<::planus::Offset<CommonMemoryRead>>
        for CommonMemoryReadBuilder<(T0, T1)>
    {
        type Prepared = ::planus::Offset<CommonMemoryRead>;

        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<CommonMemoryRead> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl<
            T0: ::planus::WriteAs<::planus::Offset<[u64]>>,
            T1: ::planus::WriteAs<::planus::Offset<[u64]>>,
        > ::planus::WriteAsOptional<::planus::Offset<CommonMemoryRead>>
        for CommonMemoryReadBuilder<(T0, T1)>
    {
        type Prepared = ::planus::Offset<CommonMemoryRead>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<CommonMemoryRead>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl<
            T0: ::planus::WriteAs<::planus::Offset<[u64]>>,
            T1: ::planus::WriteAs<::planus::Offset<[u64]>>,
        > ::planus::WriteAsOffset<CommonMemoryRead> for CommonMemoryReadBuilder<(T0, T1)>
    {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<CommonMemoryRead> {
            let (v0, v1) = &self.0;
            CommonMemoryRead::create(builder, v0, v1)
        }
    }

    /// Reference to a deserialized [CommonMemoryRead].
    #[derive(Copy, Clone)]
    pub struct CommonMemoryReadRef<'a>(#[allow(dead_code)] ::planus::table_reader::Table<'a>);

    impl<'a> CommonMemoryReadRef<'a> {
        /// Getter for the [`address_one` field](CommonMemoryRead#structfield.address_one).
        #[inline]
        pub fn address_one(&self) -> ::planus::Result<::planus::Vector<'a, u64>> {
            self.0.access_required(0, "CommonMemoryRead", "address_one")
        }

        /// Getter for the [`len_one` field](CommonMemoryRead#structfield.len_one).
        #[inline]
        pub fn len_one(&self) -> ::planus::Result<::planus::Vector<'a, u64>> {
            self.0.access_required(1, "CommonMemoryRead", "len_one")
        }
    }

    impl<'a> ::core::fmt::Debug for CommonMemoryReadRef<'a> {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            let mut f = f.debug_struct("CommonMemoryReadRef");
            f.field("address_one", &self.address_one());
            f.field("len_one", &self.len_one());
            f.finish()
        }
    }

    impl<'a> ::core::convert::TryFrom<CommonMemoryReadRef<'a>> for CommonMemoryRead {
        type Error = ::planus::Error;

        #[allow(unreachable_code)]
        fn try_from(value: CommonMemoryReadRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(Self {
                address_one: value.address_one()?.to_vec()?,
                len_one: value.len_one()?.to_vec()?,
            })
        }
    }

    impl<'a> ::planus::TableRead<'a> for CommonMemoryReadRef<'a> {
        #[inline]
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            ::core::result::Result::Ok(Self(::planus::table_reader::Table::from_buffer(
                buffer, offset,
            )?))
        }
    }

    impl<'a> ::planus::VectorReadInner<'a> for CommonMemoryReadRef<'a> {
        type Error = ::planus::Error;
        const STRIDE: usize = 4;

        unsafe fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(buffer, offset).map_err(|error_kind| {
                error_kind.with_error_location(
                    "[CommonMemoryReadRef]",
                    "get",
                    buffer.offset_from_start,
                )
            })
        }
    }

    /// # Safety
    /// The planus compiler generates implementations that initialize
    /// the bytes in `write_values`.
    unsafe impl ::planus::VectorWrite<::planus::Offset<CommonMemoryRead>> for CommonMemoryRead {
        type Value = ::planus::Offset<CommonMemoryRead>;
        const STRIDE: usize = 4;
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> Self::Value {
            ::planus::WriteAs::prepare(self, builder)
        }

        #[inline]
        unsafe fn write_values(
            values: &[::planus::Offset<CommonMemoryRead>],
            bytes: *mut ::core::mem::MaybeUninit<u8>,
            buffer_position: u32,
        ) {
            let bytes = bytes as *mut [::core::mem::MaybeUninit<u8>; 4];
            for (i, v) in ::core::iter::Iterator::enumerate(values.iter()) {
                ::planus::WriteAsPrimitive::write(
                    v,
                    ::planus::Cursor::new(unsafe { &mut *bytes.add(i) }),
                    buffer_position - (Self::STRIDE * i) as u32,
                );
            }
        }
    }

    impl<'a> ::planus::ReadAsRoot<'a> for CommonMemoryReadRef<'a> {
        fn read_as_root(slice: &'a [u8]) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(
                ::planus::SliceWithStartOffset {
                    buffer: slice,
                    offset_from_start: 0,
                },
                0,
            )
            .map_err(|error_kind| {
                error_kind.with_error_location("[CommonMemoryReadRef]", "read_as_root", 0)
            })
        }
    }

    /// The table `ComRecvValue`
    ///
    /// Generated from these locations:
    /// * Table `ComRecvValue` in the file `fbs:15`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct ComRecvValue {
        /// The field `type_one` in the table `ComRecvValue`
        pub type_one: ::planus::alloc::vec::Vec<self::ComRecvType>,
    }

    #[allow(clippy::derivable_impls)]
    impl ::core::default::Default for ComRecvValue {
        fn default() -> Self {
            Self {
                type_one: ::core::default::Default::default(),
            }
        }
    }

    impl ComRecvValue {
        /// Creates a [ComRecvValueBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> ComRecvValueBuilder<()> {
            ComRecvValueBuilder(())
        }

        #[allow(clippy::too_many_arguments)]
        pub fn create(
            builder: &mut ::planus::Builder,
            field_type_one: impl ::planus::WriteAsUnionVector<self::ComRecvType>,
        ) -> ::planus::Offset<Self> {
            let prepared_type_one = field_type_one.prepare(builder);

            let mut table_writer: ::planus::table_writer::TableWriter<8> =
                ::core::default::Default::default();
            table_writer.write_entry::<::planus::Offset<[u8]>>(0);
            table_writer.write_entry::<::planus::Offset<[::planus::Offset<self::ComRecvType>]>>(1);

            unsafe {
                table_writer.finish(builder, |object_writer| {
                    object_writer.write::<_, _, 4>(&prepared_type_one.tags_offset());
                    object_writer.write::<_, _, 4>(&prepared_type_one.values_offset());
                });
            }
            builder.current_offset()
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRecvValue>> for ComRecvValue {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRecvValue> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRecvValue>> for ComRecvValue {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRecvValue>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRecvValue> for ComRecvValue {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRecvValue> {
            ComRecvValue::create(builder, &self.type_one)
        }
    }

    /// Builder for serializing an instance of the [ComRecvValue] type.
    ///
    /// Can be created using the [ComRecvValue::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct ComRecvValueBuilder<State>(State);

    impl ComRecvValueBuilder<()> {
        /// Setter for the [`type_one` field](ComRecvValue#structfield.type_one).
        #[inline]
        #[allow(clippy::type_complexity)]
        pub fn type_one<T0>(self, value: T0) -> ComRecvValueBuilder<(T0,)>
        where
            T0: ::planus::WriteAsUnionVector<self::ComRecvType>,
        {
            ComRecvValueBuilder((value,))
        }
    }

    impl<T0> ComRecvValueBuilder<(T0,)> {
        /// Finish writing the builder to get an [Offset](::planus::Offset) to a serialized [ComRecvValue].
        #[inline]
        pub fn finish(self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRecvValue>
        where
            Self: ::planus::WriteAsOffset<ComRecvValue>,
        {
            ::planus::WriteAsOffset::prepare(&self, builder)
        }
    }

    impl<T0: ::planus::WriteAsUnionVector<self::ComRecvType>>
        ::planus::WriteAs<::planus::Offset<ComRecvValue>> for ComRecvValueBuilder<(T0,)>
    {
        type Prepared = ::planus::Offset<ComRecvValue>;

        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRecvValue> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl<T0: ::planus::WriteAsUnionVector<self::ComRecvType>>
        ::planus::WriteAsOptional<::planus::Offset<ComRecvValue>> for ComRecvValueBuilder<(T0,)>
    {
        type Prepared = ::planus::Offset<ComRecvValue>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRecvValue>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl<T0: ::planus::WriteAsUnionVector<self::ComRecvType>> ::planus::WriteAsOffset<ComRecvValue>
        for ComRecvValueBuilder<(T0,)>
    {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRecvValue> {
            let (v0,) = &self.0;
            ComRecvValue::create(builder, v0)
        }
    }

    /// Reference to a deserialized [ComRecvValue].
    #[derive(Copy, Clone)]
    pub struct ComRecvValueRef<'a>(#[allow(dead_code)] ::planus::table_reader::Table<'a>);

    impl<'a> ComRecvValueRef<'a> {
        /// Getter for the [`type_one` field](ComRecvValue#structfield.type_one).
        #[inline]
        pub fn type_one(
            &self,
        ) -> ::planus::Result<::planus::UnionVector<'a, self::ComRecvTypeRef<'a>>> {
            self.0
                .access_union_vector_required(0, "ComRecvValue", "type_one")
        }
    }

    impl<'a> ::core::fmt::Debug for ComRecvValueRef<'a> {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            let mut f = f.debug_struct("ComRecvValueRef");
            f.field("type_one", &self.type_one());
            f.finish()
        }
    }

    impl<'a> ::core::convert::TryFrom<ComRecvValueRef<'a>> for ComRecvValue {
        type Error = ::planus::Error;

        #[allow(unreachable_code)]
        fn try_from(value: ComRecvValueRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(Self {
                type_one: value.type_one()?.to_vec()?,
            })
        }
    }

    impl<'a> ::planus::TableRead<'a> for ComRecvValueRef<'a> {
        #[inline]
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            ::core::result::Result::Ok(Self(::planus::table_reader::Table::from_buffer(
                buffer, offset,
            )?))
        }
    }

    impl<'a> ::planus::VectorReadInner<'a> for ComRecvValueRef<'a> {
        type Error = ::planus::Error;
        const STRIDE: usize = 4;

        unsafe fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(buffer, offset).map_err(|error_kind| {
                error_kind.with_error_location("[ComRecvValueRef]", "get", buffer.offset_from_start)
            })
        }
    }

    /// # Safety
    /// The planus compiler generates implementations that initialize
    /// the bytes in `write_values`.
    unsafe impl ::planus::VectorWrite<::planus::Offset<ComRecvValue>> for ComRecvValue {
        type Value = ::planus::Offset<ComRecvValue>;
        const STRIDE: usize = 4;
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> Self::Value {
            ::planus::WriteAs::prepare(self, builder)
        }

        #[inline]
        unsafe fn write_values(
            values: &[::planus::Offset<ComRecvValue>],
            bytes: *mut ::core::mem::MaybeUninit<u8>,
            buffer_position: u32,
        ) {
            let bytes = bytes as *mut [::core::mem::MaybeUninit<u8>; 4];
            for (i, v) in ::core::iter::Iterator::enumerate(values.iter()) {
                ::planus::WriteAsPrimitive::write(
                    v,
                    ::planus::Cursor::new(unsafe { &mut *bytes.add(i) }),
                    buffer_position - (Self::STRIDE * i) as u32,
                );
            }
        }
    }

    impl<'a> ::planus::ReadAsRoot<'a> for ComRecvValueRef<'a> {
        fn read_as_root(slice: &'a [u8]) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(
                ::planus::SliceWithStartOffset {
                    buffer: slice,
                    offset_from_start: 0,
                },
                0,
            )
            .map_err(|error_kind| {
                error_kind.with_error_location("[ComRecvValueRef]", "read_as_root", 0)
            })
        }
    }

    /// The union `ComRecvType`
    ///
    /// Generated from these locations:
    /// * Union `ComRecvType` in the file `fbs:16`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub enum ComRecvType {
        /// The variant of type `ComRecvTypeCbValue` in the union `ComRecvType`
        ComRecvTypeCbValue(::planus::alloc::boxed::Box<self::ComRecvTypeCbValue>),

        /// The variant of type `ComRecvTypeCpuRegisters` in the union `ComRecvType`
        ComRecvTypeCpuRegisters(::planus::alloc::boxed::Box<self::ComRecvTypeCpuRegisters>),

        /// The variant of type `ComRecvTypeTaskdValue` in the union `ComRecvType`
        ComRecvTypeTaskdValue(::planus::alloc::boxed::Box<self::ComRecvTypeTaskdValue>),

        /// The variant of type `ComRecvTypeModmapValue` in the union `ComRecvType`
        ComRecvTypeModmapValue(::planus::alloc::boxed::Box<self::ComRecvTypeModmapValue>),

        /// The variant of type `ComRecvTypeMemRead` in the union `ComRecvType`
        ComRecvTypeMemRead(::planus::alloc::boxed::Box<self::ComRecvTypeMemRead>),

        /// The variant of type `ComRecvTypeFinish` in the union `ComRecvType`
        ComRecvTypeFinish(::planus::alloc::boxed::Box<self::ComRecvTypeFinish>),
    }

    impl ComRecvType {
        /// Creates a [ComRecvTypeBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> ComRecvTypeBuilder<::planus::Uninitialized> {
            ComRecvTypeBuilder(::planus::Uninitialized)
        }

        #[inline]
        pub fn create_com_recv_type_cb_value(
            builder: &mut ::planus::Builder,
            value: impl ::planus::WriteAsOffset<self::ComRecvTypeCbValue>,
        ) -> ::planus::UnionOffset<Self> {
            ::planus::UnionOffset::new(1, value.prepare(builder).downcast())
        }

        #[inline]
        pub fn create_com_recv_type_cpu_registers(
            builder: &mut ::planus::Builder,
            value: impl ::planus::WriteAsOffset<self::ComRecvTypeCpuRegisters>,
        ) -> ::planus::UnionOffset<Self> {
            ::planus::UnionOffset::new(2, value.prepare(builder).downcast())
        }

        #[inline]
        pub fn create_com_recv_type_taskd_value(
            builder: &mut ::planus::Builder,
            value: impl ::planus::WriteAsOffset<self::ComRecvTypeTaskdValue>,
        ) -> ::planus::UnionOffset<Self> {
            ::planus::UnionOffset::new(3, value.prepare(builder).downcast())
        }

        #[inline]
        pub fn create_com_recv_type_modmap_value(
            builder: &mut ::planus::Builder,
            value: impl ::planus::WriteAsOffset<self::ComRecvTypeModmapValue>,
        ) -> ::planus::UnionOffset<Self> {
            ::planus::UnionOffset::new(4, value.prepare(builder).downcast())
        }

        #[inline]
        pub fn create_com_recv_type_mem_read(
            builder: &mut ::planus::Builder,
            value: impl ::planus::WriteAsOffset<self::ComRecvTypeMemRead>,
        ) -> ::planus::UnionOffset<Self> {
            ::planus::UnionOffset::new(5, value.prepare(builder).downcast())
        }

        #[inline]
        pub fn create_com_recv_type_finish(
            builder: &mut ::planus::Builder,
            value: impl ::planus::WriteAsOffset<self::ComRecvTypeFinish>,
        ) -> ::planus::UnionOffset<Self> {
            ::planus::UnionOffset::new(6, value.prepare(builder).downcast())
        }
    }

    impl ::planus::WriteAsUnion<ComRecvType> for ComRecvType {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::UnionOffset<Self> {
            match self {
                Self::ComRecvTypeCbValue(value) => {
                    Self::create_com_recv_type_cb_value(builder, value)
                }
                Self::ComRecvTypeCpuRegisters(value) => {
                    Self::create_com_recv_type_cpu_registers(builder, value)
                }
                Self::ComRecvTypeTaskdValue(value) => {
                    Self::create_com_recv_type_taskd_value(builder, value)
                }
                Self::ComRecvTypeModmapValue(value) => {
                    Self::create_com_recv_type_modmap_value(builder, value)
                }
                Self::ComRecvTypeMemRead(value) => {
                    Self::create_com_recv_type_mem_read(builder, value)
                }
                Self::ComRecvTypeFinish(value) => Self::create_com_recv_type_finish(builder, value),
            }
        }
    }

    impl ::planus::WriteAsOptionalUnion<ComRecvType> for ComRecvType {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::UnionOffset<Self>> {
            ::core::option::Option::Some(::planus::WriteAsUnion::prepare(self, builder))
        }
    }

    /// Builder for serializing an instance of the [ComRecvType] type.
    ///
    /// Can be created using the [ComRecvType::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct ComRecvTypeBuilder<T>(T);

    impl ComRecvTypeBuilder<::planus::Uninitialized> {
        /// Creates an instance of the [`ComRecvTypeCbValue` variant](ComRecvType#variant.ComRecvTypeCbValue).
        #[inline]
        pub fn com_recv_type_cb_value<T>(
            self,
            value: T,
        ) -> ComRecvTypeBuilder<::planus::Initialized<1, T>>
        where
            T: ::planus::WriteAsOffset<self::ComRecvTypeCbValue>,
        {
            ComRecvTypeBuilder(::planus::Initialized(value))
        }

        /// Creates an instance of the [`ComRecvTypeCpuRegisters` variant](ComRecvType#variant.ComRecvTypeCpuRegisters).
        #[inline]
        pub fn com_recv_type_cpu_registers<T>(
            self,
            value: T,
        ) -> ComRecvTypeBuilder<::planus::Initialized<2, T>>
        where
            T: ::planus::WriteAsOffset<self::ComRecvTypeCpuRegisters>,
        {
            ComRecvTypeBuilder(::planus::Initialized(value))
        }

        /// Creates an instance of the [`ComRecvTypeTaskdValue` variant](ComRecvType#variant.ComRecvTypeTaskdValue).
        #[inline]
        pub fn com_recv_type_taskd_value<T>(
            self,
            value: T,
        ) -> ComRecvTypeBuilder<::planus::Initialized<3, T>>
        where
            T: ::planus::WriteAsOffset<self::ComRecvTypeTaskdValue>,
        {
            ComRecvTypeBuilder(::planus::Initialized(value))
        }

        /// Creates an instance of the [`ComRecvTypeModmapValue` variant](ComRecvType#variant.ComRecvTypeModmapValue).
        #[inline]
        pub fn com_recv_type_modmap_value<T>(
            self,
            value: T,
        ) -> ComRecvTypeBuilder<::planus::Initialized<4, T>>
        where
            T: ::planus::WriteAsOffset<self::ComRecvTypeModmapValue>,
        {
            ComRecvTypeBuilder(::planus::Initialized(value))
        }

        /// Creates an instance of the [`ComRecvTypeMemRead` variant](ComRecvType#variant.ComRecvTypeMemRead).
        #[inline]
        pub fn com_recv_type_mem_read<T>(
            self,
            value: T,
        ) -> ComRecvTypeBuilder<::planus::Initialized<5, T>>
        where
            T: ::planus::WriteAsOffset<self::ComRecvTypeMemRead>,
        {
            ComRecvTypeBuilder(::planus::Initialized(value))
        }

        /// Creates an instance of the [`ComRecvTypeFinish` variant](ComRecvType#variant.ComRecvTypeFinish).
        #[inline]
        pub fn com_recv_type_finish<T>(
            self,
            value: T,
        ) -> ComRecvTypeBuilder<::planus::Initialized<6, T>>
        where
            T: ::planus::WriteAsOffset<self::ComRecvTypeFinish>,
        {
            ComRecvTypeBuilder(::planus::Initialized(value))
        }
    }

    impl<const N: u8, T> ComRecvTypeBuilder<::planus::Initialized<N, T>> {
        /// Finish writing the builder to get an [UnionOffset](::planus::UnionOffset) to a serialized [ComRecvType].
        #[inline]
        pub fn finish(self, builder: &mut ::planus::Builder) -> ::planus::UnionOffset<ComRecvType>
        where
            Self: ::planus::WriteAsUnion<ComRecvType>,
        {
            ::planus::WriteAsUnion::prepare(&self, builder)
        }
    }

    impl<T> ::planus::WriteAsUnion<ComRecvType> for ComRecvTypeBuilder<::planus::Initialized<1, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRecvTypeCbValue>,
    {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::UnionOffset<ComRecvType> {
            ::planus::UnionOffset::new(1, (self.0).0.prepare(builder).downcast())
        }
    }

    impl<T> ::planus::WriteAsOptionalUnion<ComRecvType>
        for ComRecvTypeBuilder<::planus::Initialized<1, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRecvTypeCbValue>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::UnionOffset<ComRecvType>> {
            ::core::option::Option::Some(::planus::WriteAsUnion::prepare(self, builder))
        }
    }
    impl<T> ::planus::WriteAsUnion<ComRecvType> for ComRecvTypeBuilder<::planus::Initialized<2, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRecvTypeCpuRegisters>,
    {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::UnionOffset<ComRecvType> {
            ::planus::UnionOffset::new(2, (self.0).0.prepare(builder).downcast())
        }
    }

    impl<T> ::planus::WriteAsOptionalUnion<ComRecvType>
        for ComRecvTypeBuilder<::planus::Initialized<2, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRecvTypeCpuRegisters>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::UnionOffset<ComRecvType>> {
            ::core::option::Option::Some(::planus::WriteAsUnion::prepare(self, builder))
        }
    }
    impl<T> ::planus::WriteAsUnion<ComRecvType> for ComRecvTypeBuilder<::planus::Initialized<3, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRecvTypeTaskdValue>,
    {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::UnionOffset<ComRecvType> {
            ::planus::UnionOffset::new(3, (self.0).0.prepare(builder).downcast())
        }
    }

    impl<T> ::planus::WriteAsOptionalUnion<ComRecvType>
        for ComRecvTypeBuilder<::planus::Initialized<3, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRecvTypeTaskdValue>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::UnionOffset<ComRecvType>> {
            ::core::option::Option::Some(::planus::WriteAsUnion::prepare(self, builder))
        }
    }
    impl<T> ::planus::WriteAsUnion<ComRecvType> for ComRecvTypeBuilder<::planus::Initialized<4, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRecvTypeModmapValue>,
    {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::UnionOffset<ComRecvType> {
            ::planus::UnionOffset::new(4, (self.0).0.prepare(builder).downcast())
        }
    }

    impl<T> ::planus::WriteAsOptionalUnion<ComRecvType>
        for ComRecvTypeBuilder<::planus::Initialized<4, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRecvTypeModmapValue>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::UnionOffset<ComRecvType>> {
            ::core::option::Option::Some(::planus::WriteAsUnion::prepare(self, builder))
        }
    }
    impl<T> ::planus::WriteAsUnion<ComRecvType> for ComRecvTypeBuilder<::planus::Initialized<5, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRecvTypeMemRead>,
    {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::UnionOffset<ComRecvType> {
            ::planus::UnionOffset::new(5, (self.0).0.prepare(builder).downcast())
        }
    }

    impl<T> ::planus::WriteAsOptionalUnion<ComRecvType>
        for ComRecvTypeBuilder<::planus::Initialized<5, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRecvTypeMemRead>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::UnionOffset<ComRecvType>> {
            ::core::option::Option::Some(::planus::WriteAsUnion::prepare(self, builder))
        }
    }
    impl<T> ::planus::WriteAsUnion<ComRecvType> for ComRecvTypeBuilder<::planus::Initialized<6, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRecvTypeFinish>,
    {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::UnionOffset<ComRecvType> {
            ::planus::UnionOffset::new(6, (self.0).0.prepare(builder).downcast())
        }
    }

    impl<T> ::planus::WriteAsOptionalUnion<ComRecvType>
        for ComRecvTypeBuilder<::planus::Initialized<6, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRecvTypeFinish>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::UnionOffset<ComRecvType>> {
            ::core::option::Option::Some(::planus::WriteAsUnion::prepare(self, builder))
        }
    }

    /// Reference to a deserialized [ComRecvType].
    #[derive(Copy, Clone, Debug)]
    pub enum ComRecvTypeRef<'a> {
        ComRecvTypeCbValue(self::ComRecvTypeCbValueRef<'a>),
        ComRecvTypeCpuRegisters(self::ComRecvTypeCpuRegistersRef<'a>),
        ComRecvTypeTaskdValue(self::ComRecvTypeTaskdValueRef<'a>),
        ComRecvTypeModmapValue(self::ComRecvTypeModmapValueRef<'a>),
        ComRecvTypeMemRead(self::ComRecvTypeMemReadRef<'a>),
        ComRecvTypeFinish(self::ComRecvTypeFinishRef<'a>),
    }

    impl<'a> ::core::convert::TryFrom<ComRecvTypeRef<'a>> for ComRecvType {
        type Error = ::planus::Error;

        fn try_from(value: ComRecvTypeRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(match value {
                ComRecvTypeRef::ComRecvTypeCbValue(value) => Self::ComRecvTypeCbValue(
                    ::planus::alloc::boxed::Box::new(::core::convert::TryFrom::try_from(value)?),
                ),

                ComRecvTypeRef::ComRecvTypeCpuRegisters(value) => Self::ComRecvTypeCpuRegisters(
                    ::planus::alloc::boxed::Box::new(::core::convert::TryFrom::try_from(value)?),
                ),

                ComRecvTypeRef::ComRecvTypeTaskdValue(value) => Self::ComRecvTypeTaskdValue(
                    ::planus::alloc::boxed::Box::new(::core::convert::TryFrom::try_from(value)?),
                ),

                ComRecvTypeRef::ComRecvTypeModmapValue(value) => Self::ComRecvTypeModmapValue(
                    ::planus::alloc::boxed::Box::new(::core::convert::TryFrom::try_from(value)?),
                ),

                ComRecvTypeRef::ComRecvTypeMemRead(value) => Self::ComRecvTypeMemRead(
                    ::planus::alloc::boxed::Box::new(::core::convert::TryFrom::try_from(value)?),
                ),

                ComRecvTypeRef::ComRecvTypeFinish(value) => Self::ComRecvTypeFinish(
                    ::planus::alloc::boxed::Box::new(::core::convert::TryFrom::try_from(value)?),
                ),
            })
        }
    }

    impl<'a> ::planus::TableReadUnion<'a> for ComRecvTypeRef<'a> {
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            tag: u8,
            field_offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            match tag {
                1 => ::core::result::Result::Ok(Self::ComRecvTypeCbValue(
                    ::planus::TableRead::from_buffer(buffer, field_offset)?,
                )),
                2 => ::core::result::Result::Ok(Self::ComRecvTypeCpuRegisters(
                    ::planus::TableRead::from_buffer(buffer, field_offset)?,
                )),
                3 => ::core::result::Result::Ok(Self::ComRecvTypeTaskdValue(
                    ::planus::TableRead::from_buffer(buffer, field_offset)?,
                )),
                4 => ::core::result::Result::Ok(Self::ComRecvTypeModmapValue(
                    ::planus::TableRead::from_buffer(buffer, field_offset)?,
                )),
                5 => ::core::result::Result::Ok(Self::ComRecvTypeMemRead(
                    ::planus::TableRead::from_buffer(buffer, field_offset)?,
                )),
                6 => ::core::result::Result::Ok(Self::ComRecvTypeFinish(
                    ::planus::TableRead::from_buffer(buffer, field_offset)?,
                )),
                _ => ::core::result::Result::Err(::planus::errors::ErrorKind::UnknownUnionTag {
                    tag,
                }),
            }
        }
    }

    impl<'a> ::planus::VectorReadUnion<'a> for ComRecvTypeRef<'a> {
        const VECTOR_NAME: &'static str = "[ComRecvTypeRef]";
    }

    /// The table `ComRecvTypeCpuRegisters`
    ///
    /// Generated from these locations:
    /// * Table `ComRecvTypeCpuRegisters` in the file `fbs:21`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct ComRecvTypeCpuRegisters {
        /// The field `value` in the table `ComRecvTypeCpuRegisters`
        pub value: ::planus::alloc::vec::Vec<u64>,
    }

    #[allow(clippy::derivable_impls)]
    impl ::core::default::Default for ComRecvTypeCpuRegisters {
        fn default() -> Self {
            Self {
                value: ::core::default::Default::default(),
            }
        }
    }

    impl ComRecvTypeCpuRegisters {
        /// Creates a [ComRecvTypeCpuRegistersBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> ComRecvTypeCpuRegistersBuilder<()> {
            ComRecvTypeCpuRegistersBuilder(())
        }

        #[allow(clippy::too_many_arguments)]
        pub fn create(
            builder: &mut ::planus::Builder,
            field_value: impl ::planus::WriteAs<::planus::Offset<[u64]>>,
        ) -> ::planus::Offset<Self> {
            let prepared_value = field_value.prepare(builder);

            let mut table_writer: ::planus::table_writer::TableWriter<6> =
                ::core::default::Default::default();
            table_writer.write_entry::<::planus::Offset<[u64]>>(0);

            unsafe {
                table_writer.finish(builder, |object_writer| {
                    object_writer.write::<_, _, 4>(&prepared_value);
                });
            }
            builder.current_offset()
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRecvTypeCpuRegisters>> for ComRecvTypeCpuRegisters {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeCpuRegisters> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRecvTypeCpuRegisters>>
        for ComRecvTypeCpuRegisters
    {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRecvTypeCpuRegisters>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRecvTypeCpuRegisters> for ComRecvTypeCpuRegisters {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeCpuRegisters> {
            ComRecvTypeCpuRegisters::create(builder, &self.value)
        }
    }

    /// Builder for serializing an instance of the [ComRecvTypeCpuRegisters] type.
    ///
    /// Can be created using the [ComRecvTypeCpuRegisters::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct ComRecvTypeCpuRegistersBuilder<State>(State);

    impl ComRecvTypeCpuRegistersBuilder<()> {
        /// Setter for the [`value` field](ComRecvTypeCpuRegisters#structfield.value).
        #[inline]
        #[allow(clippy::type_complexity)]
        pub fn value<T0>(self, value: T0) -> ComRecvTypeCpuRegistersBuilder<(T0,)>
        where
            T0: ::planus::WriteAs<::planus::Offset<[u64]>>,
        {
            ComRecvTypeCpuRegistersBuilder((value,))
        }
    }

    impl<T0> ComRecvTypeCpuRegistersBuilder<(T0,)> {
        /// Finish writing the builder to get an [Offset](::planus::Offset) to a serialized [ComRecvTypeCpuRegisters].
        #[inline]
        pub fn finish(
            self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeCpuRegisters>
        where
            Self: ::planus::WriteAsOffset<ComRecvTypeCpuRegisters>,
        {
            ::planus::WriteAsOffset::prepare(&self, builder)
        }
    }

    impl<T0: ::planus::WriteAs<::planus::Offset<[u64]>>>
        ::planus::WriteAs<::planus::Offset<ComRecvTypeCpuRegisters>>
        for ComRecvTypeCpuRegistersBuilder<(T0,)>
    {
        type Prepared = ::planus::Offset<ComRecvTypeCpuRegisters>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeCpuRegisters> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl<T0: ::planus::WriteAs<::planus::Offset<[u64]>>>
        ::planus::WriteAsOptional<::planus::Offset<ComRecvTypeCpuRegisters>>
        for ComRecvTypeCpuRegistersBuilder<(T0,)>
    {
        type Prepared = ::planus::Offset<ComRecvTypeCpuRegisters>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRecvTypeCpuRegisters>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl<T0: ::planus::WriteAs<::planus::Offset<[u64]>>>
        ::planus::WriteAsOffset<ComRecvTypeCpuRegisters> for ComRecvTypeCpuRegistersBuilder<(T0,)>
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeCpuRegisters> {
            let (v0,) = &self.0;
            ComRecvTypeCpuRegisters::create(builder, v0)
        }
    }

    /// Reference to a deserialized [ComRecvTypeCpuRegisters].
    #[derive(Copy, Clone)]
    pub struct ComRecvTypeCpuRegistersRef<'a>(
        #[allow(dead_code)] ::planus::table_reader::Table<'a>,
    );

    impl<'a> ComRecvTypeCpuRegistersRef<'a> {
        /// Getter for the [`value` field](ComRecvTypeCpuRegisters#structfield.value).
        #[inline]
        pub fn value(&self) -> ::planus::Result<::planus::Vector<'a, u64>> {
            self.0
                .access_required(0, "ComRecvTypeCpuRegisters", "value")
        }
    }

    impl<'a> ::core::fmt::Debug for ComRecvTypeCpuRegistersRef<'a> {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            let mut f = f.debug_struct("ComRecvTypeCpuRegistersRef");
            f.field("value", &self.value());
            f.finish()
        }
    }

    impl<'a> ::core::convert::TryFrom<ComRecvTypeCpuRegistersRef<'a>> for ComRecvTypeCpuRegisters {
        type Error = ::planus::Error;

        #[allow(unreachable_code)]
        fn try_from(value: ComRecvTypeCpuRegistersRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(Self {
                value: value.value()?.to_vec()?,
            })
        }
    }

    impl<'a> ::planus::TableRead<'a> for ComRecvTypeCpuRegistersRef<'a> {
        #[inline]
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            ::core::result::Result::Ok(Self(::planus::table_reader::Table::from_buffer(
                buffer, offset,
            )?))
        }
    }

    impl<'a> ::planus::VectorReadInner<'a> for ComRecvTypeCpuRegistersRef<'a> {
        type Error = ::planus::Error;
        const STRIDE: usize = 4;

        unsafe fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(buffer, offset).map_err(|error_kind| {
                error_kind.with_error_location(
                    "[ComRecvTypeCpuRegistersRef]",
                    "get",
                    buffer.offset_from_start,
                )
            })
        }
    }

    /// # Safety
    /// The planus compiler generates implementations that initialize
    /// the bytes in `write_values`.
    unsafe impl ::planus::VectorWrite<::planus::Offset<ComRecvTypeCpuRegisters>>
        for ComRecvTypeCpuRegisters
    {
        type Value = ::planus::Offset<ComRecvTypeCpuRegisters>;
        const STRIDE: usize = 4;
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> Self::Value {
            ::planus::WriteAs::prepare(self, builder)
        }

        #[inline]
        unsafe fn write_values(
            values: &[::planus::Offset<ComRecvTypeCpuRegisters>],
            bytes: *mut ::core::mem::MaybeUninit<u8>,
            buffer_position: u32,
        ) {
            let bytes = bytes as *mut [::core::mem::MaybeUninit<u8>; 4];
            for (i, v) in ::core::iter::Iterator::enumerate(values.iter()) {
                ::planus::WriteAsPrimitive::write(
                    v,
                    ::planus::Cursor::new(unsafe { &mut *bytes.add(i) }),
                    buffer_position - (Self::STRIDE * i) as u32,
                );
            }
        }
    }

    impl<'a> ::planus::ReadAsRoot<'a> for ComRecvTypeCpuRegistersRef<'a> {
        fn read_as_root(slice: &'a [u8]) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(
                ::planus::SliceWithStartOffset {
                    buffer: slice,
                    offset_from_start: 0,
                },
                0,
            )
            .map_err(|error_kind| {
                error_kind.with_error_location("[ComRecvTypeCpuRegistersRef]", "read_as_root", 0)
            })
        }
    }

    /// The table `ComRecvTypeMemRead`
    ///
    /// Generated from these locations:
    /// * Table `ComRecvTypeMemRead` in the file `fbs:22`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct ComRecvTypeMemRead {
        /// The field `error_one` in the table `ComRecvTypeMemRead`
        pub error_one: ::planus::alloc::vec::Vec<::planus::alloc::string::String>,
    }

    #[allow(clippy::derivable_impls)]
    impl ::core::default::Default for ComRecvTypeMemRead {
        fn default() -> Self {
            Self {
                error_one: ::core::default::Default::default(),
            }
        }
    }

    impl ComRecvTypeMemRead {
        /// Creates a [ComRecvTypeMemReadBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> ComRecvTypeMemReadBuilder<()> {
            ComRecvTypeMemReadBuilder(())
        }

        #[allow(clippy::too_many_arguments)]
        pub fn create(
            builder: &mut ::planus::Builder,
            field_error_one: impl ::planus::WriteAs<::planus::Offset<[::planus::Offset<str>]>>,
        ) -> ::planus::Offset<Self> {
            let prepared_error_one = field_error_one.prepare(builder);

            let mut table_writer: ::planus::table_writer::TableWriter<6> =
                ::core::default::Default::default();
            table_writer.write_entry::<::planus::Offset<[::planus::Offset<str>]>>(0);

            unsafe {
                table_writer.finish(builder, |object_writer| {
                    object_writer.write::<_, _, 4>(&prepared_error_one);
                });
            }
            builder.current_offset()
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRecvTypeMemRead>> for ComRecvTypeMemRead {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRecvTypeMemRead> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRecvTypeMemRead>> for ComRecvTypeMemRead {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRecvTypeMemRead>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRecvTypeMemRead> for ComRecvTypeMemRead {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRecvTypeMemRead> {
            ComRecvTypeMemRead::create(builder, &self.error_one)
        }
    }

    /// Builder for serializing an instance of the [ComRecvTypeMemRead] type.
    ///
    /// Can be created using the [ComRecvTypeMemRead::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct ComRecvTypeMemReadBuilder<State>(State);

    impl ComRecvTypeMemReadBuilder<()> {
        /// Setter for the [`error_one` field](ComRecvTypeMemRead#structfield.error_one).
        #[inline]
        #[allow(clippy::type_complexity)]
        pub fn error_one<T0>(self, value: T0) -> ComRecvTypeMemReadBuilder<(T0,)>
        where
            T0: ::planus::WriteAs<::planus::Offset<[::planus::Offset<str>]>>,
        {
            ComRecvTypeMemReadBuilder((value,))
        }
    }

    impl<T0> ComRecvTypeMemReadBuilder<(T0,)> {
        /// Finish writing the builder to get an [Offset](::planus::Offset) to a serialized [ComRecvTypeMemRead].
        #[inline]
        pub fn finish(self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRecvTypeMemRead>
        where
            Self: ::planus::WriteAsOffset<ComRecvTypeMemRead>,
        {
            ::planus::WriteAsOffset::prepare(&self, builder)
        }
    }

    impl<T0: ::planus::WriteAs<::planus::Offset<[::planus::Offset<str>]>>>
        ::planus::WriteAs<::planus::Offset<ComRecvTypeMemRead>>
        for ComRecvTypeMemReadBuilder<(T0,)>
    {
        type Prepared = ::planus::Offset<ComRecvTypeMemRead>;

        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRecvTypeMemRead> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl<T0: ::planus::WriteAs<::planus::Offset<[::planus::Offset<str>]>>>
        ::planus::WriteAsOptional<::planus::Offset<ComRecvTypeMemRead>>
        for ComRecvTypeMemReadBuilder<(T0,)>
    {
        type Prepared = ::planus::Offset<ComRecvTypeMemRead>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRecvTypeMemRead>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl<T0: ::planus::WriteAs<::planus::Offset<[::planus::Offset<str>]>>>
        ::planus::WriteAsOffset<ComRecvTypeMemRead> for ComRecvTypeMemReadBuilder<(T0,)>
    {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRecvTypeMemRead> {
            let (v0,) = &self.0;
            ComRecvTypeMemRead::create(builder, v0)
        }
    }

    /// Reference to a deserialized [ComRecvTypeMemRead].
    #[derive(Copy, Clone)]
    pub struct ComRecvTypeMemReadRef<'a>(#[allow(dead_code)] ::planus::table_reader::Table<'a>);

    impl<'a> ComRecvTypeMemReadRef<'a> {
        /// Getter for the [`error_one` field](ComRecvTypeMemRead#structfield.error_one).
        #[inline]
        pub fn error_one(
            &self,
        ) -> ::planus::Result<::planus::Vector<'a, ::planus::Result<&'a ::core::primitive::str>>>
        {
            self.0.access_required(0, "ComRecvTypeMemRead", "error_one")
        }
    }

    impl<'a> ::core::fmt::Debug for ComRecvTypeMemReadRef<'a> {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            let mut f = f.debug_struct("ComRecvTypeMemReadRef");
            f.field("error_one", &self.error_one());
            f.finish()
        }
    }

    impl<'a> ::core::convert::TryFrom<ComRecvTypeMemReadRef<'a>> for ComRecvTypeMemRead {
        type Error = ::planus::Error;

        #[allow(unreachable_code)]
        fn try_from(value: ComRecvTypeMemReadRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(Self {
                error_one: value.error_one()?.to_vec_result()?,
            })
        }
    }

    impl<'a> ::planus::TableRead<'a> for ComRecvTypeMemReadRef<'a> {
        #[inline]
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            ::core::result::Result::Ok(Self(::planus::table_reader::Table::from_buffer(
                buffer, offset,
            )?))
        }
    }

    impl<'a> ::planus::VectorReadInner<'a> for ComRecvTypeMemReadRef<'a> {
        type Error = ::planus::Error;
        const STRIDE: usize = 4;

        unsafe fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(buffer, offset).map_err(|error_kind| {
                error_kind.with_error_location(
                    "[ComRecvTypeMemReadRef]",
                    "get",
                    buffer.offset_from_start,
                )
            })
        }
    }

    /// # Safety
    /// The planus compiler generates implementations that initialize
    /// the bytes in `write_values`.
    unsafe impl ::planus::VectorWrite<::planus::Offset<ComRecvTypeMemRead>> for ComRecvTypeMemRead {
        type Value = ::planus::Offset<ComRecvTypeMemRead>;
        const STRIDE: usize = 4;
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> Self::Value {
            ::planus::WriteAs::prepare(self, builder)
        }

        #[inline]
        unsafe fn write_values(
            values: &[::planus::Offset<ComRecvTypeMemRead>],
            bytes: *mut ::core::mem::MaybeUninit<u8>,
            buffer_position: u32,
        ) {
            let bytes = bytes as *mut [::core::mem::MaybeUninit<u8>; 4];
            for (i, v) in ::core::iter::Iterator::enumerate(values.iter()) {
                ::planus::WriteAsPrimitive::write(
                    v,
                    ::planus::Cursor::new(unsafe { &mut *bytes.add(i) }),
                    buffer_position - (Self::STRIDE * i) as u32,
                );
            }
        }
    }

    impl<'a> ::planus::ReadAsRoot<'a> for ComRecvTypeMemReadRef<'a> {
        fn read_as_root(slice: &'a [u8]) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(
                ::planus::SliceWithStartOffset {
                    buffer: slice,
                    offset_from_start: 0,
                },
                0,
            )
            .map_err(|error_kind| {
                error_kind.with_error_location("[ComRecvTypeMemReadRef]", "read_as_root", 0)
            })
        }
    }

    /// The table `ComRecvTypeCbValue`
    ///
    /// Generated from these locations:
    /// * Table `ComRecvTypeCbValue` in the file `fbs:23`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct ComRecvTypeCbValue {
        /// The field `type_one` in the table `ComRecvTypeCbValue`
        pub type_one: ::planus::alloc::vec::Vec<self::ComRecvTypeCbType>,
    }

    #[allow(clippy::derivable_impls)]
    impl ::core::default::Default for ComRecvTypeCbValue {
        fn default() -> Self {
            Self {
                type_one: ::core::default::Default::default(),
            }
        }
    }

    impl ComRecvTypeCbValue {
        /// Creates a [ComRecvTypeCbValueBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> ComRecvTypeCbValueBuilder<()> {
            ComRecvTypeCbValueBuilder(())
        }

        #[allow(clippy::too_many_arguments)]
        pub fn create(
            builder: &mut ::planus::Builder,
            field_type_one: impl ::planus::WriteAsUnionVector<self::ComRecvTypeCbType>,
        ) -> ::planus::Offset<Self> {
            let prepared_type_one = field_type_one.prepare(builder);

            let mut table_writer: ::planus::table_writer::TableWriter<8> =
                ::core::default::Default::default();
            table_writer.write_entry::<::planus::Offset<[u8]>>(0);
            table_writer
                .write_entry::<::planus::Offset<[::planus::Offset<self::ComRecvTypeCbType>]>>(1);

            unsafe {
                table_writer.finish(builder, |object_writer| {
                    object_writer.write::<_, _, 4>(&prepared_type_one.tags_offset());
                    object_writer.write::<_, _, 4>(&prepared_type_one.values_offset());
                });
            }
            builder.current_offset()
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRecvTypeCbValue>> for ComRecvTypeCbValue {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRecvTypeCbValue> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRecvTypeCbValue>> for ComRecvTypeCbValue {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRecvTypeCbValue>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRecvTypeCbValue> for ComRecvTypeCbValue {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRecvTypeCbValue> {
            ComRecvTypeCbValue::create(builder, &self.type_one)
        }
    }

    /// Builder for serializing an instance of the [ComRecvTypeCbValue] type.
    ///
    /// Can be created using the [ComRecvTypeCbValue::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct ComRecvTypeCbValueBuilder<State>(State);

    impl ComRecvTypeCbValueBuilder<()> {
        /// Setter for the [`type_one` field](ComRecvTypeCbValue#structfield.type_one).
        #[inline]
        #[allow(clippy::type_complexity)]
        pub fn type_one<T0>(self, value: T0) -> ComRecvTypeCbValueBuilder<(T0,)>
        where
            T0: ::planus::WriteAsUnionVector<self::ComRecvTypeCbType>,
        {
            ComRecvTypeCbValueBuilder((value,))
        }
    }

    impl<T0> ComRecvTypeCbValueBuilder<(T0,)> {
        /// Finish writing the builder to get an [Offset](::planus::Offset) to a serialized [ComRecvTypeCbValue].
        #[inline]
        pub fn finish(self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRecvTypeCbValue>
        where
            Self: ::planus::WriteAsOffset<ComRecvTypeCbValue>,
        {
            ::planus::WriteAsOffset::prepare(&self, builder)
        }
    }

    impl<T0: ::planus::WriteAsUnionVector<self::ComRecvTypeCbType>>
        ::planus::WriteAs<::planus::Offset<ComRecvTypeCbValue>>
        for ComRecvTypeCbValueBuilder<(T0,)>
    {
        type Prepared = ::planus::Offset<ComRecvTypeCbValue>;

        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRecvTypeCbValue> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl<T0: ::planus::WriteAsUnionVector<self::ComRecvTypeCbType>>
        ::planus::WriteAsOptional<::planus::Offset<ComRecvTypeCbValue>>
        for ComRecvTypeCbValueBuilder<(T0,)>
    {
        type Prepared = ::planus::Offset<ComRecvTypeCbValue>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRecvTypeCbValue>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl<T0: ::planus::WriteAsUnionVector<self::ComRecvTypeCbType>>
        ::planus::WriteAsOffset<ComRecvTypeCbValue> for ComRecvTypeCbValueBuilder<(T0,)>
    {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRecvTypeCbValue> {
            let (v0,) = &self.0;
            ComRecvTypeCbValue::create(builder, v0)
        }
    }

    /// Reference to a deserialized [ComRecvTypeCbValue].
    #[derive(Copy, Clone)]
    pub struct ComRecvTypeCbValueRef<'a>(#[allow(dead_code)] ::planus::table_reader::Table<'a>);

    impl<'a> ComRecvTypeCbValueRef<'a> {
        /// Getter for the [`type_one` field](ComRecvTypeCbValue#structfield.type_one).
        #[inline]
        pub fn type_one(
            &self,
        ) -> ::planus::Result<::planus::UnionVector<'a, self::ComRecvTypeCbTypeRef<'a>>> {
            self.0
                .access_union_vector_required(0, "ComRecvTypeCbValue", "type_one")
        }
    }

    impl<'a> ::core::fmt::Debug for ComRecvTypeCbValueRef<'a> {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            let mut f = f.debug_struct("ComRecvTypeCbValueRef");
            f.field("type_one", &self.type_one());
            f.finish()
        }
    }

    impl<'a> ::core::convert::TryFrom<ComRecvTypeCbValueRef<'a>> for ComRecvTypeCbValue {
        type Error = ::planus::Error;

        #[allow(unreachable_code)]
        fn try_from(value: ComRecvTypeCbValueRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(Self {
                type_one: value.type_one()?.to_vec()?,
            })
        }
    }

    impl<'a> ::planus::TableRead<'a> for ComRecvTypeCbValueRef<'a> {
        #[inline]
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            ::core::result::Result::Ok(Self(::planus::table_reader::Table::from_buffer(
                buffer, offset,
            )?))
        }
    }

    impl<'a> ::planus::VectorReadInner<'a> for ComRecvTypeCbValueRef<'a> {
        type Error = ::planus::Error;
        const STRIDE: usize = 4;

        unsafe fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(buffer, offset).map_err(|error_kind| {
                error_kind.with_error_location(
                    "[ComRecvTypeCbValueRef]",
                    "get",
                    buffer.offset_from_start,
                )
            })
        }
    }

    /// # Safety
    /// The planus compiler generates implementations that initialize
    /// the bytes in `write_values`.
    unsafe impl ::planus::VectorWrite<::planus::Offset<ComRecvTypeCbValue>> for ComRecvTypeCbValue {
        type Value = ::planus::Offset<ComRecvTypeCbValue>;
        const STRIDE: usize = 4;
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> Self::Value {
            ::planus::WriteAs::prepare(self, builder)
        }

        #[inline]
        unsafe fn write_values(
            values: &[::planus::Offset<ComRecvTypeCbValue>],
            bytes: *mut ::core::mem::MaybeUninit<u8>,
            buffer_position: u32,
        ) {
            let bytes = bytes as *mut [::core::mem::MaybeUninit<u8>; 4];
            for (i, v) in ::core::iter::Iterator::enumerate(values.iter()) {
                ::planus::WriteAsPrimitive::write(
                    v,
                    ::planus::Cursor::new(unsafe { &mut *bytes.add(i) }),
                    buffer_position - (Self::STRIDE * i) as u32,
                );
            }
        }
    }

    impl<'a> ::planus::ReadAsRoot<'a> for ComRecvTypeCbValueRef<'a> {
        fn read_as_root(slice: &'a [u8]) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(
                ::planus::SliceWithStartOffset {
                    buffer: slice,
                    offset_from_start: 0,
                },
                0,
            )
            .map_err(|error_kind| {
                error_kind.with_error_location("[ComRecvTypeCbValueRef]", "read_as_root", 0)
            })
        }
    }

    /// The union `ComRecvTypeCbType`
    ///
    /// Generated from these locations:
    /// * Union `ComRecvTypeCbType` in the file `fbs:24`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub enum ComRecvTypeCbType {
        /// The variant of type `ComRecvTypeCbTypeExec` in the union `ComRecvTypeCbType`
        ComRecvTypeCbTypeExec(::planus::alloc::boxed::Box<self::ComRecvTypeCbTypeExec>),

        /// The variant of type `ComRecvTypeCbTypeMemread` in the union `ComRecvTypeCbType`
        ComRecvTypeCbTypeMemread(::planus::alloc::boxed::Box<self::ComRecvTypeCbTypeMemread>),
    }

    impl ComRecvTypeCbType {
        /// Creates a [ComRecvTypeCbTypeBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> ComRecvTypeCbTypeBuilder<::planus::Uninitialized> {
            ComRecvTypeCbTypeBuilder(::planus::Uninitialized)
        }

        #[inline]
        pub fn create_com_recv_type_cb_type_exec(
            builder: &mut ::planus::Builder,
            value: impl ::planus::WriteAsOffset<self::ComRecvTypeCbTypeExec>,
        ) -> ::planus::UnionOffset<Self> {
            ::planus::UnionOffset::new(1, value.prepare(builder).downcast())
        }

        #[inline]
        pub fn create_com_recv_type_cb_type_memread(
            builder: &mut ::planus::Builder,
            value: impl ::planus::WriteAsOffset<self::ComRecvTypeCbTypeMemread>,
        ) -> ::planus::UnionOffset<Self> {
            ::planus::UnionOffset::new(2, value.prepare(builder).downcast())
        }
    }

    impl ::planus::WriteAsUnion<ComRecvTypeCbType> for ComRecvTypeCbType {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::UnionOffset<Self> {
            match self {
                Self::ComRecvTypeCbTypeExec(value) => {
                    Self::create_com_recv_type_cb_type_exec(builder, value)
                }
                Self::ComRecvTypeCbTypeMemread(value) => {
                    Self::create_com_recv_type_cb_type_memread(builder, value)
                }
            }
        }
    }

    impl ::planus::WriteAsOptionalUnion<ComRecvTypeCbType> for ComRecvTypeCbType {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::UnionOffset<Self>> {
            ::core::option::Option::Some(::planus::WriteAsUnion::prepare(self, builder))
        }
    }

    /// Builder for serializing an instance of the [ComRecvTypeCbType] type.
    ///
    /// Can be created using the [ComRecvTypeCbType::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct ComRecvTypeCbTypeBuilder<T>(T);

    impl ComRecvTypeCbTypeBuilder<::planus::Uninitialized> {
        /// Creates an instance of the [`ComRecvTypeCbTypeExec` variant](ComRecvTypeCbType#variant.ComRecvTypeCbTypeExec).
        #[inline]
        pub fn com_recv_type_cb_type_exec<T>(
            self,
            value: T,
        ) -> ComRecvTypeCbTypeBuilder<::planus::Initialized<1, T>>
        where
            T: ::planus::WriteAsOffset<self::ComRecvTypeCbTypeExec>,
        {
            ComRecvTypeCbTypeBuilder(::planus::Initialized(value))
        }

        /// Creates an instance of the [`ComRecvTypeCbTypeMemread` variant](ComRecvTypeCbType#variant.ComRecvTypeCbTypeMemread).
        #[inline]
        pub fn com_recv_type_cb_type_memread<T>(
            self,
            value: T,
        ) -> ComRecvTypeCbTypeBuilder<::planus::Initialized<2, T>>
        where
            T: ::planus::WriteAsOffset<self::ComRecvTypeCbTypeMemread>,
        {
            ComRecvTypeCbTypeBuilder(::planus::Initialized(value))
        }
    }

    impl<const N: u8, T> ComRecvTypeCbTypeBuilder<::planus::Initialized<N, T>> {
        /// Finish writing the builder to get an [UnionOffset](::planus::UnionOffset) to a serialized [ComRecvTypeCbType].
        #[inline]
        pub fn finish(
            self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::UnionOffset<ComRecvTypeCbType>
        where
            Self: ::planus::WriteAsUnion<ComRecvTypeCbType>,
        {
            ::planus::WriteAsUnion::prepare(&self, builder)
        }
    }

    impl<T> ::planus::WriteAsUnion<ComRecvTypeCbType>
        for ComRecvTypeCbTypeBuilder<::planus::Initialized<1, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRecvTypeCbTypeExec>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::UnionOffset<ComRecvTypeCbType> {
            ::planus::UnionOffset::new(1, (self.0).0.prepare(builder).downcast())
        }
    }

    impl<T> ::planus::WriteAsOptionalUnion<ComRecvTypeCbType>
        for ComRecvTypeCbTypeBuilder<::planus::Initialized<1, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRecvTypeCbTypeExec>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::UnionOffset<ComRecvTypeCbType>> {
            ::core::option::Option::Some(::planus::WriteAsUnion::prepare(self, builder))
        }
    }
    impl<T> ::planus::WriteAsUnion<ComRecvTypeCbType>
        for ComRecvTypeCbTypeBuilder<::planus::Initialized<2, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRecvTypeCbTypeMemread>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::UnionOffset<ComRecvTypeCbType> {
            ::planus::UnionOffset::new(2, (self.0).0.prepare(builder).downcast())
        }
    }

    impl<T> ::planus::WriteAsOptionalUnion<ComRecvTypeCbType>
        for ComRecvTypeCbTypeBuilder<::planus::Initialized<2, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRecvTypeCbTypeMemread>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::UnionOffset<ComRecvTypeCbType>> {
            ::core::option::Option::Some(::planus::WriteAsUnion::prepare(self, builder))
        }
    }

    /// Reference to a deserialized [ComRecvTypeCbType].
    #[derive(Copy, Clone, Debug)]
    pub enum ComRecvTypeCbTypeRef<'a> {
        ComRecvTypeCbTypeExec(self::ComRecvTypeCbTypeExecRef<'a>),
        ComRecvTypeCbTypeMemread(self::ComRecvTypeCbTypeMemreadRef<'a>),
    }

    impl<'a> ::core::convert::TryFrom<ComRecvTypeCbTypeRef<'a>> for ComRecvTypeCbType {
        type Error = ::planus::Error;

        fn try_from(value: ComRecvTypeCbTypeRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(match value {
                ComRecvTypeCbTypeRef::ComRecvTypeCbTypeExec(value) => Self::ComRecvTypeCbTypeExec(
                    ::planus::alloc::boxed::Box::new(::core::convert::TryFrom::try_from(value)?),
                ),

                ComRecvTypeCbTypeRef::ComRecvTypeCbTypeMemread(value) => {
                    Self::ComRecvTypeCbTypeMemread(::planus::alloc::boxed::Box::new(
                        ::core::convert::TryFrom::try_from(value)?,
                    ))
                }
            })
        }
    }

    impl<'a> ::planus::TableReadUnion<'a> for ComRecvTypeCbTypeRef<'a> {
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            tag: u8,
            field_offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            match tag {
                1 => ::core::result::Result::Ok(Self::ComRecvTypeCbTypeExec(
                    ::planus::TableRead::from_buffer(buffer, field_offset)?,
                )),
                2 => ::core::result::Result::Ok(Self::ComRecvTypeCbTypeMemread(
                    ::planus::TableRead::from_buffer(buffer, field_offset)?,
                )),
                _ => ::core::result::Result::Err(::planus::errors::ErrorKind::UnknownUnionTag {
                    tag,
                }),
            }
        }
    }

    impl<'a> ::planus::VectorReadUnion<'a> for ComRecvTypeCbTypeRef<'a> {
        const VECTOR_NAME: &'static str = "[ComRecvTypeCbTypeRef]";
    }

    /// The table `ComRecvTypeCbTypeExec`
    ///
    /// Generated from these locations:
    /// * Table `ComRecvTypeCbTypeExec` in the file `fbs:25`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct ComRecvTypeCbTypeExec {
        /// The field `is_insn_one` in the table `ComRecvTypeCbTypeExec`
        pub is_insn_one: ::planus::alloc::vec::Vec<bool>,
        /// The field `details_one` in the table `ComRecvTypeCbTypeExec`
        pub details_one: ::planus::alloc::vec::Vec<self::ComRecvTypeCbTypeDetails>,
    }

    #[allow(clippy::derivable_impls)]
    impl ::core::default::Default for ComRecvTypeCbTypeExec {
        fn default() -> Self {
            Self {
                is_insn_one: ::core::default::Default::default(),
                details_one: ::core::default::Default::default(),
            }
        }
    }

    impl ComRecvTypeCbTypeExec {
        /// Creates a [ComRecvTypeCbTypeExecBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> ComRecvTypeCbTypeExecBuilder<()> {
            ComRecvTypeCbTypeExecBuilder(())
        }

        #[allow(clippy::too_many_arguments)]
        pub fn create(
            builder: &mut ::planus::Builder,
            field_is_insn_one: impl ::planus::WriteAs<::planus::Offset<[bool]>>,
            field_details_one: impl ::planus::WriteAs<
                ::planus::Offset<[::planus::Offset<self::ComRecvTypeCbTypeDetails>]>,
            >,
        ) -> ::planus::Offset<Self> {
            let prepared_is_insn_one = field_is_insn_one.prepare(builder);
            let prepared_details_one = field_details_one.prepare(builder);

            let mut table_writer: ::planus::table_writer::TableWriter<8> =
                ::core::default::Default::default();
            table_writer.write_entry::<::planus::Offset<[bool]>>(0);
            table_writer.write_entry::<::planus::Offset<[::planus::Offset<self::ComRecvTypeCbTypeDetails>]>>(1);

            unsafe {
                table_writer.finish(builder, |object_writer| {
                    object_writer.write::<_, _, 4>(&prepared_is_insn_one);
                    object_writer.write::<_, _, 4>(&prepared_details_one);
                });
            }
            builder.current_offset()
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRecvTypeCbTypeExec>> for ComRecvTypeCbTypeExec {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeCbTypeExec> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRecvTypeCbTypeExec>> for ComRecvTypeCbTypeExec {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRecvTypeCbTypeExec>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRecvTypeCbTypeExec> for ComRecvTypeCbTypeExec {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeCbTypeExec> {
            ComRecvTypeCbTypeExec::create(builder, &self.is_insn_one, &self.details_one)
        }
    }

    /// Builder for serializing an instance of the [ComRecvTypeCbTypeExec] type.
    ///
    /// Can be created using the [ComRecvTypeCbTypeExec::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct ComRecvTypeCbTypeExecBuilder<State>(State);

    impl ComRecvTypeCbTypeExecBuilder<()> {
        /// Setter for the [`is_insn_one` field](ComRecvTypeCbTypeExec#structfield.is_insn_one).
        #[inline]
        #[allow(clippy::type_complexity)]
        pub fn is_insn_one<T0>(self, value: T0) -> ComRecvTypeCbTypeExecBuilder<(T0,)>
        where
            T0: ::planus::WriteAs<::planus::Offset<[bool]>>,
        {
            ComRecvTypeCbTypeExecBuilder((value,))
        }
    }

    impl<T0> ComRecvTypeCbTypeExecBuilder<(T0,)> {
        /// Setter for the [`details_one` field](ComRecvTypeCbTypeExec#structfield.details_one).
        #[inline]
        #[allow(clippy::type_complexity)]
        pub fn details_one<T1>(self, value: T1) -> ComRecvTypeCbTypeExecBuilder<(T0, T1)>
        where
            T1: ::planus::WriteAs<
                ::planus::Offset<[::planus::Offset<self::ComRecvTypeCbTypeDetails>]>,
            >,
        {
            let (v0,) = self.0;
            ComRecvTypeCbTypeExecBuilder((v0, value))
        }
    }

    impl<T0, T1> ComRecvTypeCbTypeExecBuilder<(T0, T1)> {
        /// Finish writing the builder to get an [Offset](::planus::Offset) to a serialized [ComRecvTypeCbTypeExec].
        #[inline]
        pub fn finish(
            self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeCbTypeExec>
        where
            Self: ::planus::WriteAsOffset<ComRecvTypeCbTypeExec>,
        {
            ::planus::WriteAsOffset::prepare(&self, builder)
        }
    }

    impl<
            T0: ::planus::WriteAs<::planus::Offset<[bool]>>,
            T1: ::planus::WriteAs<::planus::Offset<[::planus::Offset<self::ComRecvTypeCbTypeDetails>]>>,
        > ::planus::WriteAs<::planus::Offset<ComRecvTypeCbTypeExec>>
        for ComRecvTypeCbTypeExecBuilder<(T0, T1)>
    {
        type Prepared = ::planus::Offset<ComRecvTypeCbTypeExec>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeCbTypeExec> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl<
            T0: ::planus::WriteAs<::planus::Offset<[bool]>>,
            T1: ::planus::WriteAs<::planus::Offset<[::planus::Offset<self::ComRecvTypeCbTypeDetails>]>>,
        > ::planus::WriteAsOptional<::planus::Offset<ComRecvTypeCbTypeExec>>
        for ComRecvTypeCbTypeExecBuilder<(T0, T1)>
    {
        type Prepared = ::planus::Offset<ComRecvTypeCbTypeExec>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRecvTypeCbTypeExec>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl<
            T0: ::planus::WriteAs<::planus::Offset<[bool]>>,
            T1: ::planus::WriteAs<::planus::Offset<[::planus::Offset<self::ComRecvTypeCbTypeDetails>]>>,
        > ::planus::WriteAsOffset<ComRecvTypeCbTypeExec>
        for ComRecvTypeCbTypeExecBuilder<(T0, T1)>
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeCbTypeExec> {
            let (v0, v1) = &self.0;
            ComRecvTypeCbTypeExec::create(builder, v0, v1)
        }
    }

    /// Reference to a deserialized [ComRecvTypeCbTypeExec].
    #[derive(Copy, Clone)]
    pub struct ComRecvTypeCbTypeExecRef<'a>(#[allow(dead_code)] ::planus::table_reader::Table<'a>);

    impl<'a> ComRecvTypeCbTypeExecRef<'a> {
        /// Getter for the [`is_insn_one` field](ComRecvTypeCbTypeExec#structfield.is_insn_one).
        #[inline]
        pub fn is_insn_one(&self) -> ::planus::Result<::planus::Vector<'a, bool>> {
            self.0
                .access_required(0, "ComRecvTypeCbTypeExec", "is_insn_one")
        }

        /// Getter for the [`details_one` field](ComRecvTypeCbTypeExec#structfield.details_one).
        #[inline]
        pub fn details_one(
            &self,
        ) -> ::planus::Result<
            ::planus::Vector<'a, ::planus::Result<self::ComRecvTypeCbTypeDetailsRef<'a>>>,
        > {
            self.0
                .access_required(1, "ComRecvTypeCbTypeExec", "details_one")
        }
    }

    impl<'a> ::core::fmt::Debug for ComRecvTypeCbTypeExecRef<'a> {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            let mut f = f.debug_struct("ComRecvTypeCbTypeExecRef");
            f.field("is_insn_one", &self.is_insn_one());
            f.field("details_one", &self.details_one());
            f.finish()
        }
    }

    impl<'a> ::core::convert::TryFrom<ComRecvTypeCbTypeExecRef<'a>> for ComRecvTypeCbTypeExec {
        type Error = ::planus::Error;

        #[allow(unreachable_code)]
        fn try_from(value: ComRecvTypeCbTypeExecRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(Self {
                is_insn_one: value.is_insn_one()?.to_vec()?,
                details_one: value.details_one()?.to_vec_result()?,
            })
        }
    }

    impl<'a> ::planus::TableRead<'a> for ComRecvTypeCbTypeExecRef<'a> {
        #[inline]
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            ::core::result::Result::Ok(Self(::planus::table_reader::Table::from_buffer(
                buffer, offset,
            )?))
        }
    }

    impl<'a> ::planus::VectorReadInner<'a> for ComRecvTypeCbTypeExecRef<'a> {
        type Error = ::planus::Error;
        const STRIDE: usize = 4;

        unsafe fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(buffer, offset).map_err(|error_kind| {
                error_kind.with_error_location(
                    "[ComRecvTypeCbTypeExecRef]",
                    "get",
                    buffer.offset_from_start,
                )
            })
        }
    }

    /// # Safety
    /// The planus compiler generates implementations that initialize
    /// the bytes in `write_values`.
    unsafe impl ::planus::VectorWrite<::planus::Offset<ComRecvTypeCbTypeExec>>
        for ComRecvTypeCbTypeExec
    {
        type Value = ::planus::Offset<ComRecvTypeCbTypeExec>;
        const STRIDE: usize = 4;
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> Self::Value {
            ::planus::WriteAs::prepare(self, builder)
        }

        #[inline]
        unsafe fn write_values(
            values: &[::planus::Offset<ComRecvTypeCbTypeExec>],
            bytes: *mut ::core::mem::MaybeUninit<u8>,
            buffer_position: u32,
        ) {
            let bytes = bytes as *mut [::core::mem::MaybeUninit<u8>; 4];
            for (i, v) in ::core::iter::Iterator::enumerate(values.iter()) {
                ::planus::WriteAsPrimitive::write(
                    v,
                    ::planus::Cursor::new(unsafe { &mut *bytes.add(i) }),
                    buffer_position - (Self::STRIDE * i) as u32,
                );
            }
        }
    }

    impl<'a> ::planus::ReadAsRoot<'a> for ComRecvTypeCbTypeExecRef<'a> {
        fn read_as_root(slice: &'a [u8]) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(
                ::planus::SliceWithStartOffset {
                    buffer: slice,
                    offset_from_start: 0,
                },
                0,
            )
            .map_err(|error_kind| {
                error_kind.with_error_location("[ComRecvTypeCbTypeExecRef]", "read_as_root", 0)
            })
        }
    }

    /// The table `ComRecvTypeCbTypeMemread`
    ///
    /// Generated from these locations:
    /// * Table `ComRecvTypeCbTypeMemread` in the file `fbs:29`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct ComRecvTypeCbTypeMemread {
        /// The field `is_phys_one` in the table `ComRecvTypeCbTypeMemread`
        pub is_phys_one: ::planus::alloc::vec::Vec<bool>,
        /// The field `details_one` in the table `ComRecvTypeCbTypeMemread`
        pub details_one: ::planus::alloc::vec::Vec<self::ComRecvTypeCbTypeDetails>,
        /// The field `read_one` in the table `ComRecvTypeCbTypeMemread`
        pub read_one: ::planus::alloc::vec::Vec<self::CommonMemoryRead>,
    }

    #[allow(clippy::derivable_impls)]
    impl ::core::default::Default for ComRecvTypeCbTypeMemread {
        fn default() -> Self {
            Self {
                is_phys_one: ::core::default::Default::default(),
                details_one: ::core::default::Default::default(),
                read_one: ::core::default::Default::default(),
            }
        }
    }

    impl ComRecvTypeCbTypeMemread {
        /// Creates a [ComRecvTypeCbTypeMemreadBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> ComRecvTypeCbTypeMemreadBuilder<()> {
            ComRecvTypeCbTypeMemreadBuilder(())
        }

        #[allow(clippy::too_many_arguments)]
        pub fn create(
            builder: &mut ::planus::Builder,
            field_is_phys_one: impl ::planus::WriteAs<::planus::Offset<[bool]>>,
            field_details_one: impl ::planus::WriteAs<
                ::planus::Offset<[::planus::Offset<self::ComRecvTypeCbTypeDetails>]>,
            >,
            field_read_one: impl ::planus::WriteAs<
                ::planus::Offset<[::planus::Offset<self::CommonMemoryRead>]>,
            >,
        ) -> ::planus::Offset<Self> {
            let prepared_is_phys_one = field_is_phys_one.prepare(builder);
            let prepared_details_one = field_details_one.prepare(builder);
            let prepared_read_one = field_read_one.prepare(builder);

            let mut table_writer: ::planus::table_writer::TableWriter<10> =
                ::core::default::Default::default();
            table_writer.write_entry::<::planus::Offset<[bool]>>(0);
            table_writer.write_entry::<::planus::Offset<[::planus::Offset<self::ComRecvTypeCbTypeDetails>]>>(1);
            table_writer
                .write_entry::<::planus::Offset<[::planus::Offset<self::CommonMemoryRead>]>>(2);

            unsafe {
                table_writer.finish(builder, |object_writer| {
                    object_writer.write::<_, _, 4>(&prepared_is_phys_one);
                    object_writer.write::<_, _, 4>(&prepared_details_one);
                    object_writer.write::<_, _, 4>(&prepared_read_one);
                });
            }
            builder.current_offset()
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRecvTypeCbTypeMemread>> for ComRecvTypeCbTypeMemread {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeCbTypeMemread> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRecvTypeCbTypeMemread>>
        for ComRecvTypeCbTypeMemread
    {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRecvTypeCbTypeMemread>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRecvTypeCbTypeMemread> for ComRecvTypeCbTypeMemread {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeCbTypeMemread> {
            ComRecvTypeCbTypeMemread::create(
                builder,
                &self.is_phys_one,
                &self.details_one,
                &self.read_one,
            )
        }
    }

    /// Builder for serializing an instance of the [ComRecvTypeCbTypeMemread] type.
    ///
    /// Can be created using the [ComRecvTypeCbTypeMemread::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct ComRecvTypeCbTypeMemreadBuilder<State>(State);

    impl ComRecvTypeCbTypeMemreadBuilder<()> {
        /// Setter for the [`is_phys_one` field](ComRecvTypeCbTypeMemread#structfield.is_phys_one).
        #[inline]
        #[allow(clippy::type_complexity)]
        pub fn is_phys_one<T0>(self, value: T0) -> ComRecvTypeCbTypeMemreadBuilder<(T0,)>
        where
            T0: ::planus::WriteAs<::planus::Offset<[bool]>>,
        {
            ComRecvTypeCbTypeMemreadBuilder((value,))
        }
    }

    impl<T0> ComRecvTypeCbTypeMemreadBuilder<(T0,)> {
        /// Setter for the [`details_one` field](ComRecvTypeCbTypeMemread#structfield.details_one).
        #[inline]
        #[allow(clippy::type_complexity)]
        pub fn details_one<T1>(self, value: T1) -> ComRecvTypeCbTypeMemreadBuilder<(T0, T1)>
        where
            T1: ::planus::WriteAs<
                ::planus::Offset<[::planus::Offset<self::ComRecvTypeCbTypeDetails>]>,
            >,
        {
            let (v0,) = self.0;
            ComRecvTypeCbTypeMemreadBuilder((v0, value))
        }
    }

    impl<T0, T1> ComRecvTypeCbTypeMemreadBuilder<(T0, T1)> {
        /// Setter for the [`read_one` field](ComRecvTypeCbTypeMemread#structfield.read_one).
        #[inline]
        #[allow(clippy::type_complexity)]
        pub fn read_one<T2>(self, value: T2) -> ComRecvTypeCbTypeMemreadBuilder<(T0, T1, T2)>
        where
            T2: ::planus::WriteAs<::planus::Offset<[::planus::Offset<self::CommonMemoryRead>]>>,
        {
            let (v0, v1) = self.0;
            ComRecvTypeCbTypeMemreadBuilder((v0, v1, value))
        }
    }

    impl<T0, T1, T2> ComRecvTypeCbTypeMemreadBuilder<(T0, T1, T2)> {
        /// Finish writing the builder to get an [Offset](::planus::Offset) to a serialized [ComRecvTypeCbTypeMemread].
        #[inline]
        pub fn finish(
            self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeCbTypeMemread>
        where
            Self: ::planus::WriteAsOffset<ComRecvTypeCbTypeMemread>,
        {
            ::planus::WriteAsOffset::prepare(&self, builder)
        }
    }

    impl<
            T0: ::planus::WriteAs<::planus::Offset<[bool]>>,
            T1: ::planus::WriteAs<::planus::Offset<[::planus::Offset<self::ComRecvTypeCbTypeDetails>]>>,
            T2: ::planus::WriteAs<::planus::Offset<[::planus::Offset<self::CommonMemoryRead>]>>,
        > ::planus::WriteAs<::planus::Offset<ComRecvTypeCbTypeMemread>>
        for ComRecvTypeCbTypeMemreadBuilder<(T0, T1, T2)>
    {
        type Prepared = ::planus::Offset<ComRecvTypeCbTypeMemread>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeCbTypeMemread> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl<
            T0: ::planus::WriteAs<::planus::Offset<[bool]>>,
            T1: ::planus::WriteAs<::planus::Offset<[::planus::Offset<self::ComRecvTypeCbTypeDetails>]>>,
            T2: ::planus::WriteAs<::planus::Offset<[::planus::Offset<self::CommonMemoryRead>]>>,
        > ::planus::WriteAsOptional<::planus::Offset<ComRecvTypeCbTypeMemread>>
        for ComRecvTypeCbTypeMemreadBuilder<(T0, T1, T2)>
    {
        type Prepared = ::planus::Offset<ComRecvTypeCbTypeMemread>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRecvTypeCbTypeMemread>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl<
            T0: ::planus::WriteAs<::planus::Offset<[bool]>>,
            T1: ::planus::WriteAs<::planus::Offset<[::planus::Offset<self::ComRecvTypeCbTypeDetails>]>>,
            T2: ::planus::WriteAs<::planus::Offset<[::planus::Offset<self::CommonMemoryRead>]>>,
        > ::planus::WriteAsOffset<ComRecvTypeCbTypeMemread>
        for ComRecvTypeCbTypeMemreadBuilder<(T0, T1, T2)>
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeCbTypeMemread> {
            let (v0, v1, v2) = &self.0;
            ComRecvTypeCbTypeMemread::create(builder, v0, v1, v2)
        }
    }

    /// Reference to a deserialized [ComRecvTypeCbTypeMemread].
    #[derive(Copy, Clone)]
    pub struct ComRecvTypeCbTypeMemreadRef<'a>(
        #[allow(dead_code)] ::planus::table_reader::Table<'a>,
    );

    impl<'a> ComRecvTypeCbTypeMemreadRef<'a> {
        /// Getter for the [`is_phys_one` field](ComRecvTypeCbTypeMemread#structfield.is_phys_one).
        #[inline]
        pub fn is_phys_one(&self) -> ::planus::Result<::planus::Vector<'a, bool>> {
            self.0
                .access_required(0, "ComRecvTypeCbTypeMemread", "is_phys_one")
        }

        /// Getter for the [`details_one` field](ComRecvTypeCbTypeMemread#structfield.details_one).
        #[inline]
        pub fn details_one(
            &self,
        ) -> ::planus::Result<
            ::planus::Vector<'a, ::planus::Result<self::ComRecvTypeCbTypeDetailsRef<'a>>>,
        > {
            self.0
                .access_required(1, "ComRecvTypeCbTypeMemread", "details_one")
        }

        /// Getter for the [`read_one` field](ComRecvTypeCbTypeMemread#structfield.read_one).
        #[inline]
        pub fn read_one(
            &self,
        ) -> ::planus::Result<::planus::Vector<'a, ::planus::Result<self::CommonMemoryReadRef<'a>>>>
        {
            self.0
                .access_required(2, "ComRecvTypeCbTypeMemread", "read_one")
        }
    }

    impl<'a> ::core::fmt::Debug for ComRecvTypeCbTypeMemreadRef<'a> {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            let mut f = f.debug_struct("ComRecvTypeCbTypeMemreadRef");
            f.field("is_phys_one", &self.is_phys_one());
            f.field("details_one", &self.details_one());
            f.field("read_one", &self.read_one());
            f.finish()
        }
    }

    impl<'a> ::core::convert::TryFrom<ComRecvTypeCbTypeMemreadRef<'a>> for ComRecvTypeCbTypeMemread {
        type Error = ::planus::Error;

        #[allow(unreachable_code)]
        fn try_from(value: ComRecvTypeCbTypeMemreadRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(Self {
                is_phys_one: value.is_phys_one()?.to_vec()?,
                details_one: value.details_one()?.to_vec_result()?,
                read_one: value.read_one()?.to_vec_result()?,
            })
        }
    }

    impl<'a> ::planus::TableRead<'a> for ComRecvTypeCbTypeMemreadRef<'a> {
        #[inline]
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            ::core::result::Result::Ok(Self(::planus::table_reader::Table::from_buffer(
                buffer, offset,
            )?))
        }
    }

    impl<'a> ::planus::VectorReadInner<'a> for ComRecvTypeCbTypeMemreadRef<'a> {
        type Error = ::planus::Error;
        const STRIDE: usize = 4;

        unsafe fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(buffer, offset).map_err(|error_kind| {
                error_kind.with_error_location(
                    "[ComRecvTypeCbTypeMemreadRef]",
                    "get",
                    buffer.offset_from_start,
                )
            })
        }
    }

    /// # Safety
    /// The planus compiler generates implementations that initialize
    /// the bytes in `write_values`.
    unsafe impl ::planus::VectorWrite<::planus::Offset<ComRecvTypeCbTypeMemread>>
        for ComRecvTypeCbTypeMemread
    {
        type Value = ::planus::Offset<ComRecvTypeCbTypeMemread>;
        const STRIDE: usize = 4;
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> Self::Value {
            ::planus::WriteAs::prepare(self, builder)
        }

        #[inline]
        unsafe fn write_values(
            values: &[::planus::Offset<ComRecvTypeCbTypeMemread>],
            bytes: *mut ::core::mem::MaybeUninit<u8>,
            buffer_position: u32,
        ) {
            let bytes = bytes as *mut [::core::mem::MaybeUninit<u8>; 4];
            for (i, v) in ::core::iter::Iterator::enumerate(values.iter()) {
                ::planus::WriteAsPrimitive::write(
                    v,
                    ::planus::Cursor::new(unsafe { &mut *bytes.add(i) }),
                    buffer_position - (Self::STRIDE * i) as u32,
                );
            }
        }
    }

    impl<'a> ::planus::ReadAsRoot<'a> for ComRecvTypeCbTypeMemreadRef<'a> {
        fn read_as_root(slice: &'a [u8]) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(
                ::planus::SliceWithStartOffset {
                    buffer: slice,
                    offset_from_start: 0,
                },
                0,
            )
            .map_err(|error_kind| {
                error_kind.with_error_location("[ComRecvTypeCbTypeMemreadRef]", "read_as_root", 0)
            })
        }
    }

    /// The table `ComRecvTypeCbTypeDetails`
    ///
    /// Generated from these locations:
    /// * Table `ComRecvTypeCbTypeDetails` in the file `fbs:34`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct ComRecvTypeCbTypeDetails {
        /// The field `pc_one` in the table `ComRecvTypeCbTypeDetails`
        pub pc_one: ::planus::alloc::vec::Vec<u64>,
        /// The field `nth_one` in the table `ComRecvTypeCbTypeDetails`
        pub nth_one: ::planus::alloc::vec::Vec<u64>,
        /// The field `rr_one` in the table `ComRecvTypeCbTypeDetails`
        pub rr_one: ::planus::alloc::vec::Vec<u64>,
    }

    #[allow(clippy::derivable_impls)]
    impl ::core::default::Default for ComRecvTypeCbTypeDetails {
        fn default() -> Self {
            Self {
                pc_one: ::core::default::Default::default(),
                nth_one: ::core::default::Default::default(),
                rr_one: ::core::default::Default::default(),
            }
        }
    }

    impl ComRecvTypeCbTypeDetails {
        /// Creates a [ComRecvTypeCbTypeDetailsBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> ComRecvTypeCbTypeDetailsBuilder<()> {
            ComRecvTypeCbTypeDetailsBuilder(())
        }

        #[allow(clippy::too_many_arguments)]
        pub fn create(
            builder: &mut ::planus::Builder,
            field_pc_one: impl ::planus::WriteAs<::planus::Offset<[u64]>>,
            field_nth_one: impl ::planus::WriteAs<::planus::Offset<[u64]>>,
            field_rr_one: impl ::planus::WriteAs<::planus::Offset<[u64]>>,
        ) -> ::planus::Offset<Self> {
            let prepared_pc_one = field_pc_one.prepare(builder);
            let prepared_nth_one = field_nth_one.prepare(builder);
            let prepared_rr_one = field_rr_one.prepare(builder);

            let mut table_writer: ::planus::table_writer::TableWriter<10> =
                ::core::default::Default::default();
            table_writer.write_entry::<::planus::Offset<[u64]>>(0);
            table_writer.write_entry::<::planus::Offset<[u64]>>(1);
            table_writer.write_entry::<::planus::Offset<[u64]>>(2);

            unsafe {
                table_writer.finish(builder, |object_writer| {
                    object_writer.write::<_, _, 4>(&prepared_pc_one);
                    object_writer.write::<_, _, 4>(&prepared_nth_one);
                    object_writer.write::<_, _, 4>(&prepared_rr_one);
                });
            }
            builder.current_offset()
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRecvTypeCbTypeDetails>> for ComRecvTypeCbTypeDetails {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeCbTypeDetails> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRecvTypeCbTypeDetails>>
        for ComRecvTypeCbTypeDetails
    {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRecvTypeCbTypeDetails>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRecvTypeCbTypeDetails> for ComRecvTypeCbTypeDetails {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeCbTypeDetails> {
            ComRecvTypeCbTypeDetails::create(builder, &self.pc_one, &self.nth_one, &self.rr_one)
        }
    }

    /// Builder for serializing an instance of the [ComRecvTypeCbTypeDetails] type.
    ///
    /// Can be created using the [ComRecvTypeCbTypeDetails::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct ComRecvTypeCbTypeDetailsBuilder<State>(State);

    impl ComRecvTypeCbTypeDetailsBuilder<()> {
        /// Setter for the [`pc_one` field](ComRecvTypeCbTypeDetails#structfield.pc_one).
        #[inline]
        #[allow(clippy::type_complexity)]
        pub fn pc_one<T0>(self, value: T0) -> ComRecvTypeCbTypeDetailsBuilder<(T0,)>
        where
            T0: ::planus::WriteAs<::planus::Offset<[u64]>>,
        {
            ComRecvTypeCbTypeDetailsBuilder((value,))
        }
    }

    impl<T0> ComRecvTypeCbTypeDetailsBuilder<(T0,)> {
        /// Setter for the [`nth_one` field](ComRecvTypeCbTypeDetails#structfield.nth_one).
        #[inline]
        #[allow(clippy::type_complexity)]
        pub fn nth_one<T1>(self, value: T1) -> ComRecvTypeCbTypeDetailsBuilder<(T0, T1)>
        where
            T1: ::planus::WriteAs<::planus::Offset<[u64]>>,
        {
            let (v0,) = self.0;
            ComRecvTypeCbTypeDetailsBuilder((v0, value))
        }
    }

    impl<T0, T1> ComRecvTypeCbTypeDetailsBuilder<(T0, T1)> {
        /// Setter for the [`rr_one` field](ComRecvTypeCbTypeDetails#structfield.rr_one).
        #[inline]
        #[allow(clippy::type_complexity)]
        pub fn rr_one<T2>(self, value: T2) -> ComRecvTypeCbTypeDetailsBuilder<(T0, T1, T2)>
        where
            T2: ::planus::WriteAs<::planus::Offset<[u64]>>,
        {
            let (v0, v1) = self.0;
            ComRecvTypeCbTypeDetailsBuilder((v0, v1, value))
        }
    }

    impl<T0, T1, T2> ComRecvTypeCbTypeDetailsBuilder<(T0, T1, T2)> {
        /// Finish writing the builder to get an [Offset](::planus::Offset) to a serialized [ComRecvTypeCbTypeDetails].
        #[inline]
        pub fn finish(
            self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeCbTypeDetails>
        where
            Self: ::planus::WriteAsOffset<ComRecvTypeCbTypeDetails>,
        {
            ::planus::WriteAsOffset::prepare(&self, builder)
        }
    }

    impl<
            T0: ::planus::WriteAs<::planus::Offset<[u64]>>,
            T1: ::planus::WriteAs<::planus::Offset<[u64]>>,
            T2: ::planus::WriteAs<::planus::Offset<[u64]>>,
        > ::planus::WriteAs<::planus::Offset<ComRecvTypeCbTypeDetails>>
        for ComRecvTypeCbTypeDetailsBuilder<(T0, T1, T2)>
    {
        type Prepared = ::planus::Offset<ComRecvTypeCbTypeDetails>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeCbTypeDetails> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl<
            T0: ::planus::WriteAs<::planus::Offset<[u64]>>,
            T1: ::planus::WriteAs<::planus::Offset<[u64]>>,
            T2: ::planus::WriteAs<::planus::Offset<[u64]>>,
        > ::planus::WriteAsOptional<::planus::Offset<ComRecvTypeCbTypeDetails>>
        for ComRecvTypeCbTypeDetailsBuilder<(T0, T1, T2)>
    {
        type Prepared = ::planus::Offset<ComRecvTypeCbTypeDetails>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRecvTypeCbTypeDetails>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl<
            T0: ::planus::WriteAs<::planus::Offset<[u64]>>,
            T1: ::planus::WriteAs<::planus::Offset<[u64]>>,
            T2: ::planus::WriteAs<::planus::Offset<[u64]>>,
        > ::planus::WriteAsOffset<ComRecvTypeCbTypeDetails>
        for ComRecvTypeCbTypeDetailsBuilder<(T0, T1, T2)>
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeCbTypeDetails> {
            let (v0, v1, v2) = &self.0;
            ComRecvTypeCbTypeDetails::create(builder, v0, v1, v2)
        }
    }

    /// Reference to a deserialized [ComRecvTypeCbTypeDetails].
    #[derive(Copy, Clone)]
    pub struct ComRecvTypeCbTypeDetailsRef<'a>(
        #[allow(dead_code)] ::planus::table_reader::Table<'a>,
    );

    impl<'a> ComRecvTypeCbTypeDetailsRef<'a> {
        /// Getter for the [`pc_one` field](ComRecvTypeCbTypeDetails#structfield.pc_one).
        #[inline]
        pub fn pc_one(&self) -> ::planus::Result<::planus::Vector<'a, u64>> {
            self.0
                .access_required(0, "ComRecvTypeCbTypeDetails", "pc_one")
        }

        /// Getter for the [`nth_one` field](ComRecvTypeCbTypeDetails#structfield.nth_one).
        #[inline]
        pub fn nth_one(&self) -> ::planus::Result<::planus::Vector<'a, u64>> {
            self.0
                .access_required(1, "ComRecvTypeCbTypeDetails", "nth_one")
        }

        /// Getter for the [`rr_one` field](ComRecvTypeCbTypeDetails#structfield.rr_one).
        #[inline]
        pub fn rr_one(&self) -> ::planus::Result<::planus::Vector<'a, u64>> {
            self.0
                .access_required(2, "ComRecvTypeCbTypeDetails", "rr_one")
        }
    }

    impl<'a> ::core::fmt::Debug for ComRecvTypeCbTypeDetailsRef<'a> {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            let mut f = f.debug_struct("ComRecvTypeCbTypeDetailsRef");
            f.field("pc_one", &self.pc_one());
            f.field("nth_one", &self.nth_one());
            f.field("rr_one", &self.rr_one());
            f.finish()
        }
    }

    impl<'a> ::core::convert::TryFrom<ComRecvTypeCbTypeDetailsRef<'a>> for ComRecvTypeCbTypeDetails {
        type Error = ::planus::Error;

        #[allow(unreachable_code)]
        fn try_from(value: ComRecvTypeCbTypeDetailsRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(Self {
                pc_one: value.pc_one()?.to_vec()?,
                nth_one: value.nth_one()?.to_vec()?,
                rr_one: value.rr_one()?.to_vec()?,
            })
        }
    }

    impl<'a> ::planus::TableRead<'a> for ComRecvTypeCbTypeDetailsRef<'a> {
        #[inline]
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            ::core::result::Result::Ok(Self(::planus::table_reader::Table::from_buffer(
                buffer, offset,
            )?))
        }
    }

    impl<'a> ::planus::VectorReadInner<'a> for ComRecvTypeCbTypeDetailsRef<'a> {
        type Error = ::planus::Error;
        const STRIDE: usize = 4;

        unsafe fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(buffer, offset).map_err(|error_kind| {
                error_kind.with_error_location(
                    "[ComRecvTypeCbTypeDetailsRef]",
                    "get",
                    buffer.offset_from_start,
                )
            })
        }
    }

    /// # Safety
    /// The planus compiler generates implementations that initialize
    /// the bytes in `write_values`.
    unsafe impl ::planus::VectorWrite<::planus::Offset<ComRecvTypeCbTypeDetails>>
        for ComRecvTypeCbTypeDetails
    {
        type Value = ::planus::Offset<ComRecvTypeCbTypeDetails>;
        const STRIDE: usize = 4;
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> Self::Value {
            ::planus::WriteAs::prepare(self, builder)
        }

        #[inline]
        unsafe fn write_values(
            values: &[::planus::Offset<ComRecvTypeCbTypeDetails>],
            bytes: *mut ::core::mem::MaybeUninit<u8>,
            buffer_position: u32,
        ) {
            let bytes = bytes as *mut [::core::mem::MaybeUninit<u8>; 4];
            for (i, v) in ::core::iter::Iterator::enumerate(values.iter()) {
                ::planus::WriteAsPrimitive::write(
                    v,
                    ::planus::Cursor::new(unsafe { &mut *bytes.add(i) }),
                    buffer_position - (Self::STRIDE * i) as u32,
                );
            }
        }
    }

    impl<'a> ::planus::ReadAsRoot<'a> for ComRecvTypeCbTypeDetailsRef<'a> {
        fn read_as_root(slice: &'a [u8]) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(
                ::planus::SliceWithStartOffset {
                    buffer: slice,
                    offset_from_start: 0,
                },
                0,
            )
            .map_err(|error_kind| {
                error_kind.with_error_location("[ComRecvTypeCbTypeDetailsRef]", "read_as_root", 0)
            })
        }
    }

    /// The table `ComRecvTypeModmapValue`
    ///
    /// Generated from these locations:
    /// * Table `ComRecvTypeModmapValue` in the file `fbs:39`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct ComRecvTypeModmapValue {
        /// The field `type_one` in the table `ComRecvTypeModmapValue`
        pub type_one: ::planus::alloc::vec::Vec<self::ComRecvTypeModmapType>,
    }

    #[allow(clippy::derivable_impls)]
    impl ::core::default::Default for ComRecvTypeModmapValue {
        fn default() -> Self {
            Self {
                type_one: ::core::default::Default::default(),
            }
        }
    }

    impl ComRecvTypeModmapValue {
        /// Creates a [ComRecvTypeModmapValueBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> ComRecvTypeModmapValueBuilder<()> {
            ComRecvTypeModmapValueBuilder(())
        }

        #[allow(clippy::too_many_arguments)]
        pub fn create(
            builder: &mut ::planus::Builder,
            field_type_one: impl ::planus::WriteAsUnionVector<self::ComRecvTypeModmapType>,
        ) -> ::planus::Offset<Self> {
            let prepared_type_one = field_type_one.prepare(builder);

            let mut table_writer: ::planus::table_writer::TableWriter<8> =
                ::core::default::Default::default();
            table_writer.write_entry::<::planus::Offset<[u8]>>(0);
            table_writer
                .write_entry::<::planus::Offset<[::planus::Offset<self::ComRecvTypeModmapType>]>>(
                    1,
                );

            unsafe {
                table_writer.finish(builder, |object_writer| {
                    object_writer.write::<_, _, 4>(&prepared_type_one.tags_offset());
                    object_writer.write::<_, _, 4>(&prepared_type_one.values_offset());
                });
            }
            builder.current_offset()
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRecvTypeModmapValue>> for ComRecvTypeModmapValue {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeModmapValue> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRecvTypeModmapValue>>
        for ComRecvTypeModmapValue
    {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRecvTypeModmapValue>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRecvTypeModmapValue> for ComRecvTypeModmapValue {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeModmapValue> {
            ComRecvTypeModmapValue::create(builder, &self.type_one)
        }
    }

    /// Builder for serializing an instance of the [ComRecvTypeModmapValue] type.
    ///
    /// Can be created using the [ComRecvTypeModmapValue::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct ComRecvTypeModmapValueBuilder<State>(State);

    impl ComRecvTypeModmapValueBuilder<()> {
        /// Setter for the [`type_one` field](ComRecvTypeModmapValue#structfield.type_one).
        #[inline]
        #[allow(clippy::type_complexity)]
        pub fn type_one<T0>(self, value: T0) -> ComRecvTypeModmapValueBuilder<(T0,)>
        where
            T0: ::planus::WriteAsUnionVector<self::ComRecvTypeModmapType>,
        {
            ComRecvTypeModmapValueBuilder((value,))
        }
    }

    impl<T0> ComRecvTypeModmapValueBuilder<(T0,)> {
        /// Finish writing the builder to get an [Offset](::planus::Offset) to a serialized [ComRecvTypeModmapValue].
        #[inline]
        pub fn finish(
            self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeModmapValue>
        where
            Self: ::planus::WriteAsOffset<ComRecvTypeModmapValue>,
        {
            ::planus::WriteAsOffset::prepare(&self, builder)
        }
    }

    impl<T0: ::planus::WriteAsUnionVector<self::ComRecvTypeModmapType>>
        ::planus::WriteAs<::planus::Offset<ComRecvTypeModmapValue>>
        for ComRecvTypeModmapValueBuilder<(T0,)>
    {
        type Prepared = ::planus::Offset<ComRecvTypeModmapValue>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeModmapValue> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl<T0: ::planus::WriteAsUnionVector<self::ComRecvTypeModmapType>>
        ::planus::WriteAsOptional<::planus::Offset<ComRecvTypeModmapValue>>
        for ComRecvTypeModmapValueBuilder<(T0,)>
    {
        type Prepared = ::planus::Offset<ComRecvTypeModmapValue>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRecvTypeModmapValue>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl<T0: ::planus::WriteAsUnionVector<self::ComRecvTypeModmapType>>
        ::planus::WriteAsOffset<ComRecvTypeModmapValue> for ComRecvTypeModmapValueBuilder<(T0,)>
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeModmapValue> {
            let (v0,) = &self.0;
            ComRecvTypeModmapValue::create(builder, v0)
        }
    }

    /// Reference to a deserialized [ComRecvTypeModmapValue].
    #[derive(Copy, Clone)]
    pub struct ComRecvTypeModmapValueRef<'a>(#[allow(dead_code)] ::planus::table_reader::Table<'a>);

    impl<'a> ComRecvTypeModmapValueRef<'a> {
        /// Getter for the [`type_one` field](ComRecvTypeModmapValue#structfield.type_one).
        #[inline]
        pub fn type_one(
            &self,
        ) -> ::planus::Result<::planus::UnionVector<'a, self::ComRecvTypeModmapTypeRef<'a>>>
        {
            self.0
                .access_union_vector_required(0, "ComRecvTypeModmapValue", "type_one")
        }
    }

    impl<'a> ::core::fmt::Debug for ComRecvTypeModmapValueRef<'a> {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            let mut f = f.debug_struct("ComRecvTypeModmapValueRef");
            f.field("type_one", &self.type_one());
            f.finish()
        }
    }

    impl<'a> ::core::convert::TryFrom<ComRecvTypeModmapValueRef<'a>> for ComRecvTypeModmapValue {
        type Error = ::planus::Error;

        #[allow(unreachable_code)]
        fn try_from(value: ComRecvTypeModmapValueRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(Self {
                type_one: value.type_one()?.to_vec()?,
            })
        }
    }

    impl<'a> ::planus::TableRead<'a> for ComRecvTypeModmapValueRef<'a> {
        #[inline]
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            ::core::result::Result::Ok(Self(::planus::table_reader::Table::from_buffer(
                buffer, offset,
            )?))
        }
    }

    impl<'a> ::planus::VectorReadInner<'a> for ComRecvTypeModmapValueRef<'a> {
        type Error = ::planus::Error;
        const STRIDE: usize = 4;

        unsafe fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(buffer, offset).map_err(|error_kind| {
                error_kind.with_error_location(
                    "[ComRecvTypeModmapValueRef]",
                    "get",
                    buffer.offset_from_start,
                )
            })
        }
    }

    /// # Safety
    /// The planus compiler generates implementations that initialize
    /// the bytes in `write_values`.
    unsafe impl ::planus::VectorWrite<::planus::Offset<ComRecvTypeModmapValue>>
        for ComRecvTypeModmapValue
    {
        type Value = ::planus::Offset<ComRecvTypeModmapValue>;
        const STRIDE: usize = 4;
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> Self::Value {
            ::planus::WriteAs::prepare(self, builder)
        }

        #[inline]
        unsafe fn write_values(
            values: &[::planus::Offset<ComRecvTypeModmapValue>],
            bytes: *mut ::core::mem::MaybeUninit<u8>,
            buffer_position: u32,
        ) {
            let bytes = bytes as *mut [::core::mem::MaybeUninit<u8>; 4];
            for (i, v) in ::core::iter::Iterator::enumerate(values.iter()) {
                ::planus::WriteAsPrimitive::write(
                    v,
                    ::planus::Cursor::new(unsafe { &mut *bytes.add(i) }),
                    buffer_position - (Self::STRIDE * i) as u32,
                );
            }
        }
    }

    impl<'a> ::planus::ReadAsRoot<'a> for ComRecvTypeModmapValueRef<'a> {
        fn read_as_root(slice: &'a [u8]) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(
                ::planus::SliceWithStartOffset {
                    buffer: slice,
                    offset_from_start: 0,
                },
                0,
            )
            .map_err(|error_kind| {
                error_kind.with_error_location("[ComRecvTypeModmapValueRef]", "read_as_root", 0)
            })
        }
    }

    /// The union `ComRecvTypeModmapType`
    ///
    /// Generated from these locations:
    /// * Union `ComRecvTypeModmapType` in the file `fbs:40`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub enum ComRecvTypeModmapType {
        /// The variant of type `ComRecvTypeModmapTypeData` in the union `ComRecvTypeModmapType`
        ComRecvTypeModmapTypeData(::planus::alloc::boxed::Box<self::ComRecvTypeModmapTypeData>),

        /// The variant of type `ComRecvTypeModmapTypeFinish` in the union `ComRecvTypeModmapType`
        ComRecvTypeModmapTypeFinish(::planus::alloc::boxed::Box<self::ComRecvTypeModmapTypeFinish>),
    }

    impl ComRecvTypeModmapType {
        /// Creates a [ComRecvTypeModmapTypeBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> ComRecvTypeModmapTypeBuilder<::planus::Uninitialized> {
            ComRecvTypeModmapTypeBuilder(::planus::Uninitialized)
        }

        #[inline]
        pub fn create_com_recv_type_modmap_type_data(
            builder: &mut ::planus::Builder,
            value: impl ::planus::WriteAsOffset<self::ComRecvTypeModmapTypeData>,
        ) -> ::planus::UnionOffset<Self> {
            ::planus::UnionOffset::new(1, value.prepare(builder).downcast())
        }

        #[inline]
        pub fn create_com_recv_type_modmap_type_finish(
            builder: &mut ::planus::Builder,
            value: impl ::planus::WriteAsOffset<self::ComRecvTypeModmapTypeFinish>,
        ) -> ::planus::UnionOffset<Self> {
            ::planus::UnionOffset::new(2, value.prepare(builder).downcast())
        }
    }

    impl ::planus::WriteAsUnion<ComRecvTypeModmapType> for ComRecvTypeModmapType {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::UnionOffset<Self> {
            match self {
                Self::ComRecvTypeModmapTypeData(value) => {
                    Self::create_com_recv_type_modmap_type_data(builder, value)
                }
                Self::ComRecvTypeModmapTypeFinish(value) => {
                    Self::create_com_recv_type_modmap_type_finish(builder, value)
                }
            }
        }
    }

    impl ::planus::WriteAsOptionalUnion<ComRecvTypeModmapType> for ComRecvTypeModmapType {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::UnionOffset<Self>> {
            ::core::option::Option::Some(::planus::WriteAsUnion::prepare(self, builder))
        }
    }

    /// Builder for serializing an instance of the [ComRecvTypeModmapType] type.
    ///
    /// Can be created using the [ComRecvTypeModmapType::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct ComRecvTypeModmapTypeBuilder<T>(T);

    impl ComRecvTypeModmapTypeBuilder<::planus::Uninitialized> {
        /// Creates an instance of the [`ComRecvTypeModmapTypeData` variant](ComRecvTypeModmapType#variant.ComRecvTypeModmapTypeData).
        #[inline]
        pub fn com_recv_type_modmap_type_data<T>(
            self,
            value: T,
        ) -> ComRecvTypeModmapTypeBuilder<::planus::Initialized<1, T>>
        where
            T: ::planus::WriteAsOffset<self::ComRecvTypeModmapTypeData>,
        {
            ComRecvTypeModmapTypeBuilder(::planus::Initialized(value))
        }

        /// Creates an instance of the [`ComRecvTypeModmapTypeFinish` variant](ComRecvTypeModmapType#variant.ComRecvTypeModmapTypeFinish).
        #[inline]
        pub fn com_recv_type_modmap_type_finish<T>(
            self,
            value: T,
        ) -> ComRecvTypeModmapTypeBuilder<::planus::Initialized<2, T>>
        where
            T: ::planus::WriteAsOffset<self::ComRecvTypeModmapTypeFinish>,
        {
            ComRecvTypeModmapTypeBuilder(::planus::Initialized(value))
        }
    }

    impl<const N: u8, T> ComRecvTypeModmapTypeBuilder<::planus::Initialized<N, T>> {
        /// Finish writing the builder to get an [UnionOffset](::planus::UnionOffset) to a serialized [ComRecvTypeModmapType].
        #[inline]
        pub fn finish(
            self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::UnionOffset<ComRecvTypeModmapType>
        where
            Self: ::planus::WriteAsUnion<ComRecvTypeModmapType>,
        {
            ::planus::WriteAsUnion::prepare(&self, builder)
        }
    }

    impl<T> ::planus::WriteAsUnion<ComRecvTypeModmapType>
        for ComRecvTypeModmapTypeBuilder<::planus::Initialized<1, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRecvTypeModmapTypeData>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::UnionOffset<ComRecvTypeModmapType> {
            ::planus::UnionOffset::new(1, (self.0).0.prepare(builder).downcast())
        }
    }

    impl<T> ::planus::WriteAsOptionalUnion<ComRecvTypeModmapType>
        for ComRecvTypeModmapTypeBuilder<::planus::Initialized<1, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRecvTypeModmapTypeData>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::UnionOffset<ComRecvTypeModmapType>> {
            ::core::option::Option::Some(::planus::WriteAsUnion::prepare(self, builder))
        }
    }
    impl<T> ::planus::WriteAsUnion<ComRecvTypeModmapType>
        for ComRecvTypeModmapTypeBuilder<::planus::Initialized<2, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRecvTypeModmapTypeFinish>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::UnionOffset<ComRecvTypeModmapType> {
            ::planus::UnionOffset::new(2, (self.0).0.prepare(builder).downcast())
        }
    }

    impl<T> ::planus::WriteAsOptionalUnion<ComRecvTypeModmapType>
        for ComRecvTypeModmapTypeBuilder<::planus::Initialized<2, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRecvTypeModmapTypeFinish>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::UnionOffset<ComRecvTypeModmapType>> {
            ::core::option::Option::Some(::planus::WriteAsUnion::prepare(self, builder))
        }
    }

    /// Reference to a deserialized [ComRecvTypeModmapType].
    #[derive(Copy, Clone, Debug)]
    pub enum ComRecvTypeModmapTypeRef<'a> {
        ComRecvTypeModmapTypeData(self::ComRecvTypeModmapTypeDataRef<'a>),
        ComRecvTypeModmapTypeFinish(self::ComRecvTypeModmapTypeFinishRef<'a>),
    }

    impl<'a> ::core::convert::TryFrom<ComRecvTypeModmapTypeRef<'a>> for ComRecvTypeModmapType {
        type Error = ::planus::Error;

        fn try_from(value: ComRecvTypeModmapTypeRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(match value {
                ComRecvTypeModmapTypeRef::ComRecvTypeModmapTypeData(value) => {
                    Self::ComRecvTypeModmapTypeData(::planus::alloc::boxed::Box::new(
                        ::core::convert::TryFrom::try_from(value)?,
                    ))
                }

                ComRecvTypeModmapTypeRef::ComRecvTypeModmapTypeFinish(value) => {
                    Self::ComRecvTypeModmapTypeFinish(::planus::alloc::boxed::Box::new(
                        ::core::convert::TryFrom::try_from(value)?,
                    ))
                }
            })
        }
    }

    impl<'a> ::planus::TableReadUnion<'a> for ComRecvTypeModmapTypeRef<'a> {
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            tag: u8,
            field_offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            match tag {
                1 => ::core::result::Result::Ok(Self::ComRecvTypeModmapTypeData(
                    ::planus::TableRead::from_buffer(buffer, field_offset)?,
                )),
                2 => ::core::result::Result::Ok(Self::ComRecvTypeModmapTypeFinish(
                    ::planus::TableRead::from_buffer(buffer, field_offset)?,
                )),
                _ => ::core::result::Result::Err(::planus::errors::ErrorKind::UnknownUnionTag {
                    tag,
                }),
            }
        }
    }

    impl<'a> ::planus::VectorReadUnion<'a> for ComRecvTypeModmapTypeRef<'a> {
        const VECTOR_NAME: &'static str = "[ComRecvTypeModmapTypeRef]";
    }

    /// The table `ComRecvTypeModmapTypeData`
    ///
    /// Generated from these locations:
    /// * Table `ComRecvTypeModmapTypeData` in the file `fbs:41`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct ComRecvTypeModmapTypeData {
        /// The field `kind_one` in the table `ComRecvTypeModmapTypeData`
        pub kind_one: ::planus::alloc::vec::Vec<self::ComRecvTypeModmapKind>,
        /// The field `modd_one` in the table `ComRecvTypeModmapTypeData`
        pub modd_one: ::planus::alloc::vec::Vec<u64>,
        /// The field `base_one` in the table `ComRecvTypeModmapTypeData`
        pub base_one: ::planus::alloc::vec::Vec<u64>,
        /// The field `base_end_one` in the table `ComRecvTypeModmapTypeData`
        pub base_end_one: ::planus::alloc::vec::Vec<u64>,
    }

    #[allow(clippy::derivable_impls)]
    impl ::core::default::Default for ComRecvTypeModmapTypeData {
        fn default() -> Self {
            Self {
                kind_one: ::core::default::Default::default(),
                modd_one: ::core::default::Default::default(),
                base_one: ::core::default::Default::default(),
                base_end_one: ::core::default::Default::default(),
            }
        }
    }

    impl ComRecvTypeModmapTypeData {
        /// Creates a [ComRecvTypeModmapTypeDataBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> ComRecvTypeModmapTypeDataBuilder<()> {
            ComRecvTypeModmapTypeDataBuilder(())
        }

        #[allow(clippy::too_many_arguments)]
        pub fn create(
            builder: &mut ::planus::Builder,
            field_kind_one: impl ::planus::WriteAs<
                ::planus::Offset<[::planus::Offset<self::ComRecvTypeModmapKind>]>,
            >,
            field_modd_one: impl ::planus::WriteAs<::planus::Offset<[u64]>>,
            field_base_one: impl ::planus::WriteAs<::planus::Offset<[u64]>>,
            field_base_end_one: impl ::planus::WriteAs<::planus::Offset<[u64]>>,
        ) -> ::planus::Offset<Self> {
            let prepared_kind_one = field_kind_one.prepare(builder);
            let prepared_modd_one = field_modd_one.prepare(builder);
            let prepared_base_one = field_base_one.prepare(builder);
            let prepared_base_end_one = field_base_end_one.prepare(builder);

            let mut table_writer: ::planus::table_writer::TableWriter<12> =
                ::core::default::Default::default();
            table_writer
                .write_entry::<::planus::Offset<[::planus::Offset<self::ComRecvTypeModmapKind>]>>(
                    0,
                );
            table_writer.write_entry::<::planus::Offset<[u64]>>(1);
            table_writer.write_entry::<::planus::Offset<[u64]>>(2);
            table_writer.write_entry::<::planus::Offset<[u64]>>(3);

            unsafe {
                table_writer.finish(builder, |object_writer| {
                    object_writer.write::<_, _, 4>(&prepared_kind_one);
                    object_writer.write::<_, _, 4>(&prepared_modd_one);
                    object_writer.write::<_, _, 4>(&prepared_base_one);
                    object_writer.write::<_, _, 4>(&prepared_base_end_one);
                });
            }
            builder.current_offset()
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRecvTypeModmapTypeData>> for ComRecvTypeModmapTypeData {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeModmapTypeData> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRecvTypeModmapTypeData>>
        for ComRecvTypeModmapTypeData
    {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRecvTypeModmapTypeData>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRecvTypeModmapTypeData> for ComRecvTypeModmapTypeData {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeModmapTypeData> {
            ComRecvTypeModmapTypeData::create(
                builder,
                &self.kind_one,
                &self.modd_one,
                &self.base_one,
                &self.base_end_one,
            )
        }
    }

    /// Builder for serializing an instance of the [ComRecvTypeModmapTypeData] type.
    ///
    /// Can be created using the [ComRecvTypeModmapTypeData::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct ComRecvTypeModmapTypeDataBuilder<State>(State);

    impl ComRecvTypeModmapTypeDataBuilder<()> {
        /// Setter for the [`kind_one` field](ComRecvTypeModmapTypeData#structfield.kind_one).
        #[inline]
        #[allow(clippy::type_complexity)]
        pub fn kind_one<T0>(self, value: T0) -> ComRecvTypeModmapTypeDataBuilder<(T0,)>
        where
            T0: ::planus::WriteAs<
                ::planus::Offset<[::planus::Offset<self::ComRecvTypeModmapKind>]>,
            >,
        {
            ComRecvTypeModmapTypeDataBuilder((value,))
        }
    }

    impl<T0> ComRecvTypeModmapTypeDataBuilder<(T0,)> {
        /// Setter for the [`modd_one` field](ComRecvTypeModmapTypeData#structfield.modd_one).
        #[inline]
        #[allow(clippy::type_complexity)]
        pub fn modd_one<T1>(self, value: T1) -> ComRecvTypeModmapTypeDataBuilder<(T0, T1)>
        where
            T1: ::planus::WriteAs<::planus::Offset<[u64]>>,
        {
            let (v0,) = self.0;
            ComRecvTypeModmapTypeDataBuilder((v0, value))
        }
    }

    impl<T0, T1> ComRecvTypeModmapTypeDataBuilder<(T0, T1)> {
        /// Setter for the [`base_one` field](ComRecvTypeModmapTypeData#structfield.base_one).
        #[inline]
        #[allow(clippy::type_complexity)]
        pub fn base_one<T2>(self, value: T2) -> ComRecvTypeModmapTypeDataBuilder<(T0, T1, T2)>
        where
            T2: ::planus::WriteAs<::planus::Offset<[u64]>>,
        {
            let (v0, v1) = self.0;
            ComRecvTypeModmapTypeDataBuilder((v0, v1, value))
        }
    }

    impl<T0, T1, T2> ComRecvTypeModmapTypeDataBuilder<(T0, T1, T2)> {
        /// Setter for the [`base_end_one` field](ComRecvTypeModmapTypeData#structfield.base_end_one).
        #[inline]
        #[allow(clippy::type_complexity)]
        pub fn base_end_one<T3>(
            self,
            value: T3,
        ) -> ComRecvTypeModmapTypeDataBuilder<(T0, T1, T2, T3)>
        where
            T3: ::planus::WriteAs<::planus::Offset<[u64]>>,
        {
            let (v0, v1, v2) = self.0;
            ComRecvTypeModmapTypeDataBuilder((v0, v1, v2, value))
        }
    }

    impl<T0, T1, T2, T3> ComRecvTypeModmapTypeDataBuilder<(T0, T1, T2, T3)> {
        /// Finish writing the builder to get an [Offset](::planus::Offset) to a serialized [ComRecvTypeModmapTypeData].
        #[inline]
        pub fn finish(
            self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeModmapTypeData>
        where
            Self: ::planus::WriteAsOffset<ComRecvTypeModmapTypeData>,
        {
            ::planus::WriteAsOffset::prepare(&self, builder)
        }
    }

    impl<
            T0: ::planus::WriteAs<::planus::Offset<[::planus::Offset<self::ComRecvTypeModmapKind>]>>,
            T1: ::planus::WriteAs<::planus::Offset<[u64]>>,
            T2: ::planus::WriteAs<::planus::Offset<[u64]>>,
            T3: ::planus::WriteAs<::planus::Offset<[u64]>>,
        > ::planus::WriteAs<::planus::Offset<ComRecvTypeModmapTypeData>>
        for ComRecvTypeModmapTypeDataBuilder<(T0, T1, T2, T3)>
    {
        type Prepared = ::planus::Offset<ComRecvTypeModmapTypeData>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeModmapTypeData> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl<
            T0: ::planus::WriteAs<::planus::Offset<[::planus::Offset<self::ComRecvTypeModmapKind>]>>,
            T1: ::planus::WriteAs<::planus::Offset<[u64]>>,
            T2: ::planus::WriteAs<::planus::Offset<[u64]>>,
            T3: ::planus::WriteAs<::planus::Offset<[u64]>>,
        > ::planus::WriteAsOptional<::planus::Offset<ComRecvTypeModmapTypeData>>
        for ComRecvTypeModmapTypeDataBuilder<(T0, T1, T2, T3)>
    {
        type Prepared = ::planus::Offset<ComRecvTypeModmapTypeData>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRecvTypeModmapTypeData>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl<
            T0: ::planus::WriteAs<::planus::Offset<[::planus::Offset<self::ComRecvTypeModmapKind>]>>,
            T1: ::planus::WriteAs<::planus::Offset<[u64]>>,
            T2: ::planus::WriteAs<::planus::Offset<[u64]>>,
            T3: ::planus::WriteAs<::planus::Offset<[u64]>>,
        > ::planus::WriteAsOffset<ComRecvTypeModmapTypeData>
        for ComRecvTypeModmapTypeDataBuilder<(T0, T1, T2, T3)>
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeModmapTypeData> {
            let (v0, v1, v2, v3) = &self.0;
            ComRecvTypeModmapTypeData::create(builder, v0, v1, v2, v3)
        }
    }

    /// Reference to a deserialized [ComRecvTypeModmapTypeData].
    #[derive(Copy, Clone)]
    pub struct ComRecvTypeModmapTypeDataRef<'a>(
        #[allow(dead_code)] ::planus::table_reader::Table<'a>,
    );

    impl<'a> ComRecvTypeModmapTypeDataRef<'a> {
        /// Getter for the [`kind_one` field](ComRecvTypeModmapTypeData#structfield.kind_one).
        #[inline]
        pub fn kind_one(
            &self,
        ) -> ::planus::Result<
            ::planus::Vector<'a, ::planus::Result<self::ComRecvTypeModmapKindRef<'a>>>,
        > {
            self.0
                .access_required(0, "ComRecvTypeModmapTypeData", "kind_one")
        }

        /// Getter for the [`modd_one` field](ComRecvTypeModmapTypeData#structfield.modd_one).
        #[inline]
        pub fn modd_one(&self) -> ::planus::Result<::planus::Vector<'a, u64>> {
            self.0
                .access_required(1, "ComRecvTypeModmapTypeData", "modd_one")
        }

        /// Getter for the [`base_one` field](ComRecvTypeModmapTypeData#structfield.base_one).
        #[inline]
        pub fn base_one(&self) -> ::planus::Result<::planus::Vector<'a, u64>> {
            self.0
                .access_required(2, "ComRecvTypeModmapTypeData", "base_one")
        }

        /// Getter for the [`base_end_one` field](ComRecvTypeModmapTypeData#structfield.base_end_one).
        #[inline]
        pub fn base_end_one(&self) -> ::planus::Result<::planus::Vector<'a, u64>> {
            self.0
                .access_required(3, "ComRecvTypeModmapTypeData", "base_end_one")
        }
    }

    impl<'a> ::core::fmt::Debug for ComRecvTypeModmapTypeDataRef<'a> {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            let mut f = f.debug_struct("ComRecvTypeModmapTypeDataRef");
            f.field("kind_one", &self.kind_one());
            f.field("modd_one", &self.modd_one());
            f.field("base_one", &self.base_one());
            f.field("base_end_one", &self.base_end_one());
            f.finish()
        }
    }

    impl<'a> ::core::convert::TryFrom<ComRecvTypeModmapTypeDataRef<'a>> for ComRecvTypeModmapTypeData {
        type Error = ::planus::Error;

        #[allow(unreachable_code)]
        fn try_from(value: ComRecvTypeModmapTypeDataRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(Self {
                kind_one: value.kind_one()?.to_vec_result()?,
                modd_one: value.modd_one()?.to_vec()?,
                base_one: value.base_one()?.to_vec()?,
                base_end_one: value.base_end_one()?.to_vec()?,
            })
        }
    }

    impl<'a> ::planus::TableRead<'a> for ComRecvTypeModmapTypeDataRef<'a> {
        #[inline]
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            ::core::result::Result::Ok(Self(::planus::table_reader::Table::from_buffer(
                buffer, offset,
            )?))
        }
    }

    impl<'a> ::planus::VectorReadInner<'a> for ComRecvTypeModmapTypeDataRef<'a> {
        type Error = ::planus::Error;
        const STRIDE: usize = 4;

        unsafe fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(buffer, offset).map_err(|error_kind| {
                error_kind.with_error_location(
                    "[ComRecvTypeModmapTypeDataRef]",
                    "get",
                    buffer.offset_from_start,
                )
            })
        }
    }

    /// # Safety
    /// The planus compiler generates implementations that initialize
    /// the bytes in `write_values`.
    unsafe impl ::planus::VectorWrite<::planus::Offset<ComRecvTypeModmapTypeData>>
        for ComRecvTypeModmapTypeData
    {
        type Value = ::planus::Offset<ComRecvTypeModmapTypeData>;
        const STRIDE: usize = 4;
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> Self::Value {
            ::planus::WriteAs::prepare(self, builder)
        }

        #[inline]
        unsafe fn write_values(
            values: &[::planus::Offset<ComRecvTypeModmapTypeData>],
            bytes: *mut ::core::mem::MaybeUninit<u8>,
            buffer_position: u32,
        ) {
            let bytes = bytes as *mut [::core::mem::MaybeUninit<u8>; 4];
            for (i, v) in ::core::iter::Iterator::enumerate(values.iter()) {
                ::planus::WriteAsPrimitive::write(
                    v,
                    ::planus::Cursor::new(unsafe { &mut *bytes.add(i) }),
                    buffer_position - (Self::STRIDE * i) as u32,
                );
            }
        }
    }

    impl<'a> ::planus::ReadAsRoot<'a> for ComRecvTypeModmapTypeDataRef<'a> {
        fn read_as_root(slice: &'a [u8]) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(
                ::planus::SliceWithStartOffset {
                    buffer: slice,
                    offset_from_start: 0,
                },
                0,
            )
            .map_err(|error_kind| {
                error_kind.with_error_location("[ComRecvTypeModmapTypeDataRef]", "read_as_root", 0)
            })
        }
    }

    /// The table `ComRecvTypeModmapTypeFinish`
    ///
    /// Generated from these locations:
    /// * Table `ComRecvTypeModmapTypeFinish` in the file `fbs:47`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct ComRecvTypeModmapTypeFinish {}

    #[allow(clippy::derivable_impls)]
    impl ::core::default::Default for ComRecvTypeModmapTypeFinish {
        fn default() -> Self {
            Self {}
        }
    }

    impl ComRecvTypeModmapTypeFinish {
        /// Creates a [ComRecvTypeModmapTypeFinishBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> ComRecvTypeModmapTypeFinishBuilder<()> {
            ComRecvTypeModmapTypeFinishBuilder(())
        }

        #[allow(clippy::too_many_arguments)]
        pub fn create(builder: &mut ::planus::Builder) -> ::planus::Offset<Self> {
            let table_writer: ::planus::table_writer::TableWriter<4> =
                ::core::default::Default::default();
            unsafe {
                table_writer.finish(builder, |_table_writer| {});
            }
            builder.current_offset()
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRecvTypeModmapTypeFinish>>
        for ComRecvTypeModmapTypeFinish
    {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeModmapTypeFinish> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRecvTypeModmapTypeFinish>>
        for ComRecvTypeModmapTypeFinish
    {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRecvTypeModmapTypeFinish>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRecvTypeModmapTypeFinish> for ComRecvTypeModmapTypeFinish {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeModmapTypeFinish> {
            ComRecvTypeModmapTypeFinish::create(builder)
        }
    }

    /// Builder for serializing an instance of the [ComRecvTypeModmapTypeFinish] type.
    ///
    /// Can be created using the [ComRecvTypeModmapTypeFinish::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct ComRecvTypeModmapTypeFinishBuilder<State>(State);

    impl ComRecvTypeModmapTypeFinishBuilder<()> {
        /// Finish writing the builder to get an [Offset](::planus::Offset) to a serialized [ComRecvTypeModmapTypeFinish].
        #[inline]
        pub fn finish(
            self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeModmapTypeFinish>
        where
            Self: ::planus::WriteAsOffset<ComRecvTypeModmapTypeFinish>,
        {
            ::planus::WriteAsOffset::prepare(&self, builder)
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRecvTypeModmapTypeFinish>>
        for ComRecvTypeModmapTypeFinishBuilder<()>
    {
        type Prepared = ::planus::Offset<ComRecvTypeModmapTypeFinish>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeModmapTypeFinish> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRecvTypeModmapTypeFinish>>
        for ComRecvTypeModmapTypeFinishBuilder<()>
    {
        type Prepared = ::planus::Offset<ComRecvTypeModmapTypeFinish>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRecvTypeModmapTypeFinish>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRecvTypeModmapTypeFinish>
        for ComRecvTypeModmapTypeFinishBuilder<()>
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeModmapTypeFinish> {
            ComRecvTypeModmapTypeFinish::create(builder)
        }
    }

    /// Reference to a deserialized [ComRecvTypeModmapTypeFinish].
    #[derive(Copy, Clone)]
    pub struct ComRecvTypeModmapTypeFinishRef<'a>(
        #[allow(dead_code)] ::planus::table_reader::Table<'a>,
    );

    impl<'a> ComRecvTypeModmapTypeFinishRef<'a> {}

    impl<'a> ::core::fmt::Debug for ComRecvTypeModmapTypeFinishRef<'a> {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            let mut f = f.debug_struct("ComRecvTypeModmapTypeFinishRef");

            f.finish()
        }
    }

    impl<'a> ::core::convert::TryFrom<ComRecvTypeModmapTypeFinishRef<'a>>
        for ComRecvTypeModmapTypeFinish
    {
        type Error = ::planus::Error;

        fn try_from(_value: ComRecvTypeModmapTypeFinishRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(Self {})
        }
    }

    impl<'a> ::planus::TableRead<'a> for ComRecvTypeModmapTypeFinishRef<'a> {
        #[inline]
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            ::core::result::Result::Ok(Self(::planus::table_reader::Table::from_buffer(
                buffer, offset,
            )?))
        }
    }

    impl<'a> ::planus::VectorReadInner<'a> for ComRecvTypeModmapTypeFinishRef<'a> {
        type Error = ::planus::Error;
        const STRIDE: usize = 4;

        unsafe fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(buffer, offset).map_err(|error_kind| {
                error_kind.with_error_location(
                    "[ComRecvTypeModmapTypeFinishRef]",
                    "get",
                    buffer.offset_from_start,
                )
            })
        }
    }

    /// # Safety
    /// The planus compiler generates implementations that initialize
    /// the bytes in `write_values`.
    unsafe impl ::planus::VectorWrite<::planus::Offset<ComRecvTypeModmapTypeFinish>>
        for ComRecvTypeModmapTypeFinish
    {
        type Value = ::planus::Offset<ComRecvTypeModmapTypeFinish>;
        const STRIDE: usize = 4;
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> Self::Value {
            ::planus::WriteAs::prepare(self, builder)
        }

        #[inline]
        unsafe fn write_values(
            values: &[::planus::Offset<ComRecvTypeModmapTypeFinish>],
            bytes: *mut ::core::mem::MaybeUninit<u8>,
            buffer_position: u32,
        ) {
            let bytes = bytes as *mut [::core::mem::MaybeUninit<u8>; 4];
            for (i, v) in ::core::iter::Iterator::enumerate(values.iter()) {
                ::planus::WriteAsPrimitive::write(
                    v,
                    ::planus::Cursor::new(unsafe { &mut *bytes.add(i) }),
                    buffer_position - (Self::STRIDE * i) as u32,
                );
            }
        }
    }

    impl<'a> ::planus::ReadAsRoot<'a> for ComRecvTypeModmapTypeFinishRef<'a> {
        fn read_as_root(slice: &'a [u8]) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(
                ::planus::SliceWithStartOffset {
                    buffer: slice,
                    offset_from_start: 0,
                },
                0,
            )
            .map_err(|error_kind| {
                error_kind.with_error_location(
                    "[ComRecvTypeModmapTypeFinishRef]",
                    "read_as_root",
                    0,
                )
            })
        }
    }

    /// The table `ComRecvTypeModmapKind`
    ///
    /// Generated from these locations:
    /// * Table `ComRecvTypeModmapKind` in the file `fbs:48`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct ComRecvTypeModmapKind {
        /// The field `value_one` in the table `ComRecvTypeModmapKind`
        pub value_one: ::planus::alloc::vec::Vec<self::ComRecvTypeModmapKindValue>,
    }

    #[allow(clippy::derivable_impls)]
    impl ::core::default::Default for ComRecvTypeModmapKind {
        fn default() -> Self {
            Self {
                value_one: ::core::default::Default::default(),
            }
        }
    }

    impl ComRecvTypeModmapKind {
        /// Creates a [ComRecvTypeModmapKindBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> ComRecvTypeModmapKindBuilder<()> {
            ComRecvTypeModmapKindBuilder(())
        }

        #[allow(clippy::too_many_arguments)]
        pub fn create(
            builder: &mut ::planus::Builder,
            field_value_one: impl ::planus::WriteAsUnionVector<self::ComRecvTypeModmapKindValue>,
        ) -> ::planus::Offset<Self> {
            let prepared_value_one = field_value_one.prepare(builder);

            let mut table_writer: ::planus::table_writer::TableWriter<8> =
                ::core::default::Default::default();
            table_writer.write_entry::<::planus::Offset<[u8]>>(0);
            table_writer.write_entry::<::planus::Offset<[::planus::Offset<self::ComRecvTypeModmapKindValue>]>>(1);

            unsafe {
                table_writer.finish(builder, |object_writer| {
                    object_writer.write::<_, _, 4>(&prepared_value_one.tags_offset());
                    object_writer.write::<_, _, 4>(&prepared_value_one.values_offset());
                });
            }
            builder.current_offset()
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRecvTypeModmapKind>> for ComRecvTypeModmapKind {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeModmapKind> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRecvTypeModmapKind>> for ComRecvTypeModmapKind {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRecvTypeModmapKind>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRecvTypeModmapKind> for ComRecvTypeModmapKind {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeModmapKind> {
            ComRecvTypeModmapKind::create(builder, &self.value_one)
        }
    }

    /// Builder for serializing an instance of the [ComRecvTypeModmapKind] type.
    ///
    /// Can be created using the [ComRecvTypeModmapKind::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct ComRecvTypeModmapKindBuilder<State>(State);

    impl ComRecvTypeModmapKindBuilder<()> {
        /// Setter for the [`value_one` field](ComRecvTypeModmapKind#structfield.value_one).
        #[inline]
        #[allow(clippy::type_complexity)]
        pub fn value_one<T0>(self, value: T0) -> ComRecvTypeModmapKindBuilder<(T0,)>
        where
            T0: ::planus::WriteAsUnionVector<self::ComRecvTypeModmapKindValue>,
        {
            ComRecvTypeModmapKindBuilder((value,))
        }
    }

    impl<T0> ComRecvTypeModmapKindBuilder<(T0,)> {
        /// Finish writing the builder to get an [Offset](::planus::Offset) to a serialized [ComRecvTypeModmapKind].
        #[inline]
        pub fn finish(
            self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeModmapKind>
        where
            Self: ::planus::WriteAsOffset<ComRecvTypeModmapKind>,
        {
            ::planus::WriteAsOffset::prepare(&self, builder)
        }
    }

    impl<T0: ::planus::WriteAsUnionVector<self::ComRecvTypeModmapKindValue>>
        ::planus::WriteAs<::planus::Offset<ComRecvTypeModmapKind>>
        for ComRecvTypeModmapKindBuilder<(T0,)>
    {
        type Prepared = ::planus::Offset<ComRecvTypeModmapKind>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeModmapKind> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl<T0: ::planus::WriteAsUnionVector<self::ComRecvTypeModmapKindValue>>
        ::planus::WriteAsOptional<::planus::Offset<ComRecvTypeModmapKind>>
        for ComRecvTypeModmapKindBuilder<(T0,)>
    {
        type Prepared = ::planus::Offset<ComRecvTypeModmapKind>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRecvTypeModmapKind>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl<T0: ::planus::WriteAsUnionVector<self::ComRecvTypeModmapKindValue>>
        ::planus::WriteAsOffset<ComRecvTypeModmapKind> for ComRecvTypeModmapKindBuilder<(T0,)>
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeModmapKind> {
            let (v0,) = &self.0;
            ComRecvTypeModmapKind::create(builder, v0)
        }
    }

    /// Reference to a deserialized [ComRecvTypeModmapKind].
    #[derive(Copy, Clone)]
    pub struct ComRecvTypeModmapKindRef<'a>(#[allow(dead_code)] ::planus::table_reader::Table<'a>);

    impl<'a> ComRecvTypeModmapKindRef<'a> {
        /// Getter for the [`value_one` field](ComRecvTypeModmapKind#structfield.value_one).
        #[inline]
        pub fn value_one(
            &self,
        ) -> ::planus::Result<::planus::UnionVector<'a, self::ComRecvTypeModmapKindValueRef<'a>>>
        {
            self.0
                .access_union_vector_required(0, "ComRecvTypeModmapKind", "value_one")
        }
    }

    impl<'a> ::core::fmt::Debug for ComRecvTypeModmapKindRef<'a> {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            let mut f = f.debug_struct("ComRecvTypeModmapKindRef");
            f.field("value_one", &self.value_one());
            f.finish()
        }
    }

    impl<'a> ::core::convert::TryFrom<ComRecvTypeModmapKindRef<'a>> for ComRecvTypeModmapKind {
        type Error = ::planus::Error;

        #[allow(unreachable_code)]
        fn try_from(value: ComRecvTypeModmapKindRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(Self {
                value_one: value.value_one()?.to_vec()?,
            })
        }
    }

    impl<'a> ::planus::TableRead<'a> for ComRecvTypeModmapKindRef<'a> {
        #[inline]
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            ::core::result::Result::Ok(Self(::planus::table_reader::Table::from_buffer(
                buffer, offset,
            )?))
        }
    }

    impl<'a> ::planus::VectorReadInner<'a> for ComRecvTypeModmapKindRef<'a> {
        type Error = ::planus::Error;
        const STRIDE: usize = 4;

        unsafe fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(buffer, offset).map_err(|error_kind| {
                error_kind.with_error_location(
                    "[ComRecvTypeModmapKindRef]",
                    "get",
                    buffer.offset_from_start,
                )
            })
        }
    }

    /// # Safety
    /// The planus compiler generates implementations that initialize
    /// the bytes in `write_values`.
    unsafe impl ::planus::VectorWrite<::planus::Offset<ComRecvTypeModmapKind>>
        for ComRecvTypeModmapKind
    {
        type Value = ::planus::Offset<ComRecvTypeModmapKind>;
        const STRIDE: usize = 4;
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> Self::Value {
            ::planus::WriteAs::prepare(self, builder)
        }

        #[inline]
        unsafe fn write_values(
            values: &[::planus::Offset<ComRecvTypeModmapKind>],
            bytes: *mut ::core::mem::MaybeUninit<u8>,
            buffer_position: u32,
        ) {
            let bytes = bytes as *mut [::core::mem::MaybeUninit<u8>; 4];
            for (i, v) in ::core::iter::Iterator::enumerate(values.iter()) {
                ::planus::WriteAsPrimitive::write(
                    v,
                    ::planus::Cursor::new(unsafe { &mut *bytes.add(i) }),
                    buffer_position - (Self::STRIDE * i) as u32,
                );
            }
        }
    }

    impl<'a> ::planus::ReadAsRoot<'a> for ComRecvTypeModmapKindRef<'a> {
        fn read_as_root(slice: &'a [u8]) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(
                ::planus::SliceWithStartOffset {
                    buffer: slice,
                    offset_from_start: 0,
                },
                0,
            )
            .map_err(|error_kind| {
                error_kind.with_error_location("[ComRecvTypeModmapKindRef]", "read_as_root", 0)
            })
        }
    }

    /// The union `ComRecvTypeModmapKindValue`
    ///
    /// Generated from these locations:
    /// * Union `ComRecvTypeModmapKindValue` in the file `fbs:49`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub enum ComRecvTypeModmapKindValue {
        /// The variant of type `ComRecvTypeModmapKindStack` in the union `ComRecvTypeModmapKindValue`
        ComRecvTypeModmapKindStack(::planus::alloc::boxed::Box<self::ComRecvTypeModmapKindStack>),

        /// The variant of type `ComRecvTypeModmapKindHeap` in the union `ComRecvTypeModmapKindValue`
        ComRecvTypeModmapKindHeap(::planus::alloc::boxed::Box<self::ComRecvTypeModmapKindHeap>),

        /// The variant of type `ComRecvTypeModmapKindFile` in the union `ComRecvTypeModmapKindValue`
        ComRecvTypeModmapKindFile(::planus::alloc::boxed::Box<self::ComRecvTypeModmapKindFile>),

        /// The variant of type `ComRecvTypeModmapKindUnknown` in the union `ComRecvTypeModmapKindValue`
        ComRecvTypeModmapKindUnknown(
            ::planus::alloc::boxed::Box<self::ComRecvTypeModmapKindUnknown>,
        ),
    }

    impl ComRecvTypeModmapKindValue {
        /// Creates a [ComRecvTypeModmapKindValueBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> ComRecvTypeModmapKindValueBuilder<::planus::Uninitialized> {
            ComRecvTypeModmapKindValueBuilder(::planus::Uninitialized)
        }

        #[inline]
        pub fn create_com_recv_type_modmap_kind_stack(
            builder: &mut ::planus::Builder,
            value: impl ::planus::WriteAsOffset<self::ComRecvTypeModmapKindStack>,
        ) -> ::planus::UnionOffset<Self> {
            ::planus::UnionOffset::new(1, value.prepare(builder).downcast())
        }

        #[inline]
        pub fn create_com_recv_type_modmap_kind_heap(
            builder: &mut ::planus::Builder,
            value: impl ::planus::WriteAsOffset<self::ComRecvTypeModmapKindHeap>,
        ) -> ::planus::UnionOffset<Self> {
            ::planus::UnionOffset::new(2, value.prepare(builder).downcast())
        }

        #[inline]
        pub fn create_com_recv_type_modmap_kind_file(
            builder: &mut ::planus::Builder,
            value: impl ::planus::WriteAsOffset<self::ComRecvTypeModmapKindFile>,
        ) -> ::planus::UnionOffset<Self> {
            ::planus::UnionOffset::new(3, value.prepare(builder).downcast())
        }

        #[inline]
        pub fn create_com_recv_type_modmap_kind_unknown(
            builder: &mut ::planus::Builder,
            value: impl ::planus::WriteAsOffset<self::ComRecvTypeModmapKindUnknown>,
        ) -> ::planus::UnionOffset<Self> {
            ::planus::UnionOffset::new(4, value.prepare(builder).downcast())
        }
    }

    impl ::planus::WriteAsUnion<ComRecvTypeModmapKindValue> for ComRecvTypeModmapKindValue {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::UnionOffset<Self> {
            match self {
                Self::ComRecvTypeModmapKindStack(value) => {
                    Self::create_com_recv_type_modmap_kind_stack(builder, value)
                }
                Self::ComRecvTypeModmapKindHeap(value) => {
                    Self::create_com_recv_type_modmap_kind_heap(builder, value)
                }
                Self::ComRecvTypeModmapKindFile(value) => {
                    Self::create_com_recv_type_modmap_kind_file(builder, value)
                }
                Self::ComRecvTypeModmapKindUnknown(value) => {
                    Self::create_com_recv_type_modmap_kind_unknown(builder, value)
                }
            }
        }
    }

    impl ::planus::WriteAsOptionalUnion<ComRecvTypeModmapKindValue> for ComRecvTypeModmapKindValue {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::UnionOffset<Self>> {
            ::core::option::Option::Some(::planus::WriteAsUnion::prepare(self, builder))
        }
    }

    /// Builder for serializing an instance of the [ComRecvTypeModmapKindValue] type.
    ///
    /// Can be created using the [ComRecvTypeModmapKindValue::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct ComRecvTypeModmapKindValueBuilder<T>(T);

    impl ComRecvTypeModmapKindValueBuilder<::planus::Uninitialized> {
        /// Creates an instance of the [`ComRecvTypeModmapKindStack` variant](ComRecvTypeModmapKindValue#variant.ComRecvTypeModmapKindStack).
        #[inline]
        pub fn com_recv_type_modmap_kind_stack<T>(
            self,
            value: T,
        ) -> ComRecvTypeModmapKindValueBuilder<::planus::Initialized<1, T>>
        where
            T: ::planus::WriteAsOffset<self::ComRecvTypeModmapKindStack>,
        {
            ComRecvTypeModmapKindValueBuilder(::planus::Initialized(value))
        }

        /// Creates an instance of the [`ComRecvTypeModmapKindHeap` variant](ComRecvTypeModmapKindValue#variant.ComRecvTypeModmapKindHeap).
        #[inline]
        pub fn com_recv_type_modmap_kind_heap<T>(
            self,
            value: T,
        ) -> ComRecvTypeModmapKindValueBuilder<::planus::Initialized<2, T>>
        where
            T: ::planus::WriteAsOffset<self::ComRecvTypeModmapKindHeap>,
        {
            ComRecvTypeModmapKindValueBuilder(::planus::Initialized(value))
        }

        /// Creates an instance of the [`ComRecvTypeModmapKindFile` variant](ComRecvTypeModmapKindValue#variant.ComRecvTypeModmapKindFile).
        #[inline]
        pub fn com_recv_type_modmap_kind_file<T>(
            self,
            value: T,
        ) -> ComRecvTypeModmapKindValueBuilder<::planus::Initialized<3, T>>
        where
            T: ::planus::WriteAsOffset<self::ComRecvTypeModmapKindFile>,
        {
            ComRecvTypeModmapKindValueBuilder(::planus::Initialized(value))
        }

        /// Creates an instance of the [`ComRecvTypeModmapKindUnknown` variant](ComRecvTypeModmapKindValue#variant.ComRecvTypeModmapKindUnknown).
        #[inline]
        pub fn com_recv_type_modmap_kind_unknown<T>(
            self,
            value: T,
        ) -> ComRecvTypeModmapKindValueBuilder<::planus::Initialized<4, T>>
        where
            T: ::planus::WriteAsOffset<self::ComRecvTypeModmapKindUnknown>,
        {
            ComRecvTypeModmapKindValueBuilder(::planus::Initialized(value))
        }
    }

    impl<const N: u8, T> ComRecvTypeModmapKindValueBuilder<::planus::Initialized<N, T>> {
        /// Finish writing the builder to get an [UnionOffset](::planus::UnionOffset) to a serialized [ComRecvTypeModmapKindValue].
        #[inline]
        pub fn finish(
            self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::UnionOffset<ComRecvTypeModmapKindValue>
        where
            Self: ::planus::WriteAsUnion<ComRecvTypeModmapKindValue>,
        {
            ::planus::WriteAsUnion::prepare(&self, builder)
        }
    }

    impl<T> ::planus::WriteAsUnion<ComRecvTypeModmapKindValue>
        for ComRecvTypeModmapKindValueBuilder<::planus::Initialized<1, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRecvTypeModmapKindStack>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::UnionOffset<ComRecvTypeModmapKindValue> {
            ::planus::UnionOffset::new(1, (self.0).0.prepare(builder).downcast())
        }
    }

    impl<T> ::planus::WriteAsOptionalUnion<ComRecvTypeModmapKindValue>
        for ComRecvTypeModmapKindValueBuilder<::planus::Initialized<1, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRecvTypeModmapKindStack>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::UnionOffset<ComRecvTypeModmapKindValue>> {
            ::core::option::Option::Some(::planus::WriteAsUnion::prepare(self, builder))
        }
    }
    impl<T> ::planus::WriteAsUnion<ComRecvTypeModmapKindValue>
        for ComRecvTypeModmapKindValueBuilder<::planus::Initialized<2, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRecvTypeModmapKindHeap>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::UnionOffset<ComRecvTypeModmapKindValue> {
            ::planus::UnionOffset::new(2, (self.0).0.prepare(builder).downcast())
        }
    }

    impl<T> ::planus::WriteAsOptionalUnion<ComRecvTypeModmapKindValue>
        for ComRecvTypeModmapKindValueBuilder<::planus::Initialized<2, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRecvTypeModmapKindHeap>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::UnionOffset<ComRecvTypeModmapKindValue>> {
            ::core::option::Option::Some(::planus::WriteAsUnion::prepare(self, builder))
        }
    }
    impl<T> ::planus::WriteAsUnion<ComRecvTypeModmapKindValue>
        for ComRecvTypeModmapKindValueBuilder<::planus::Initialized<3, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRecvTypeModmapKindFile>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::UnionOffset<ComRecvTypeModmapKindValue> {
            ::planus::UnionOffset::new(3, (self.0).0.prepare(builder).downcast())
        }
    }

    impl<T> ::planus::WriteAsOptionalUnion<ComRecvTypeModmapKindValue>
        for ComRecvTypeModmapKindValueBuilder<::planus::Initialized<3, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRecvTypeModmapKindFile>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::UnionOffset<ComRecvTypeModmapKindValue>> {
            ::core::option::Option::Some(::planus::WriteAsUnion::prepare(self, builder))
        }
    }
    impl<T> ::planus::WriteAsUnion<ComRecvTypeModmapKindValue>
        for ComRecvTypeModmapKindValueBuilder<::planus::Initialized<4, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRecvTypeModmapKindUnknown>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::UnionOffset<ComRecvTypeModmapKindValue> {
            ::planus::UnionOffset::new(4, (self.0).0.prepare(builder).downcast())
        }
    }

    impl<T> ::planus::WriteAsOptionalUnion<ComRecvTypeModmapKindValue>
        for ComRecvTypeModmapKindValueBuilder<::planus::Initialized<4, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRecvTypeModmapKindUnknown>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::UnionOffset<ComRecvTypeModmapKindValue>> {
            ::core::option::Option::Some(::planus::WriteAsUnion::prepare(self, builder))
        }
    }

    /// Reference to a deserialized [ComRecvTypeModmapKindValue].
    #[derive(Copy, Clone, Debug)]
    pub enum ComRecvTypeModmapKindValueRef<'a> {
        ComRecvTypeModmapKindStack(self::ComRecvTypeModmapKindStackRef<'a>),
        ComRecvTypeModmapKindHeap(self::ComRecvTypeModmapKindHeapRef<'a>),
        ComRecvTypeModmapKindFile(self::ComRecvTypeModmapKindFileRef<'a>),
        ComRecvTypeModmapKindUnknown(self::ComRecvTypeModmapKindUnknownRef<'a>),
    }

    impl<'a> ::core::convert::TryFrom<ComRecvTypeModmapKindValueRef<'a>>
        for ComRecvTypeModmapKindValue
    {
        type Error = ::planus::Error;

        fn try_from(value: ComRecvTypeModmapKindValueRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(match value {
                ComRecvTypeModmapKindValueRef::ComRecvTypeModmapKindStack(value) => {
                    Self::ComRecvTypeModmapKindStack(::planus::alloc::boxed::Box::new(
                        ::core::convert::TryFrom::try_from(value)?,
                    ))
                }

                ComRecvTypeModmapKindValueRef::ComRecvTypeModmapKindHeap(value) => {
                    Self::ComRecvTypeModmapKindHeap(::planus::alloc::boxed::Box::new(
                        ::core::convert::TryFrom::try_from(value)?,
                    ))
                }

                ComRecvTypeModmapKindValueRef::ComRecvTypeModmapKindFile(value) => {
                    Self::ComRecvTypeModmapKindFile(::planus::alloc::boxed::Box::new(
                        ::core::convert::TryFrom::try_from(value)?,
                    ))
                }

                ComRecvTypeModmapKindValueRef::ComRecvTypeModmapKindUnknown(value) => {
                    Self::ComRecvTypeModmapKindUnknown(::planus::alloc::boxed::Box::new(
                        ::core::convert::TryFrom::try_from(value)?,
                    ))
                }
            })
        }
    }

    impl<'a> ::planus::TableReadUnion<'a> for ComRecvTypeModmapKindValueRef<'a> {
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            tag: u8,
            field_offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            match tag {
                1 => ::core::result::Result::Ok(Self::ComRecvTypeModmapKindStack(
                    ::planus::TableRead::from_buffer(buffer, field_offset)?,
                )),
                2 => ::core::result::Result::Ok(Self::ComRecvTypeModmapKindHeap(
                    ::planus::TableRead::from_buffer(buffer, field_offset)?,
                )),
                3 => ::core::result::Result::Ok(Self::ComRecvTypeModmapKindFile(
                    ::planus::TableRead::from_buffer(buffer, field_offset)?,
                )),
                4 => ::core::result::Result::Ok(Self::ComRecvTypeModmapKindUnknown(
                    ::planus::TableRead::from_buffer(buffer, field_offset)?,
                )),
                _ => ::core::result::Result::Err(::planus::errors::ErrorKind::UnknownUnionTag {
                    tag,
                }),
            }
        }
    }

    impl<'a> ::planus::VectorReadUnion<'a> for ComRecvTypeModmapKindValueRef<'a> {
        const VECTOR_NAME: &'static str = "[ComRecvTypeModmapKindValueRef]";
    }

    /// The table `ComRecvTypeModmapKindStack`
    ///
    /// Generated from these locations:
    /// * Table `ComRecvTypeModmapKindStack` in the file `fbs:50`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct ComRecvTypeModmapKindStack {}

    #[allow(clippy::derivable_impls)]
    impl ::core::default::Default for ComRecvTypeModmapKindStack {
        fn default() -> Self {
            Self {}
        }
    }

    impl ComRecvTypeModmapKindStack {
        /// Creates a [ComRecvTypeModmapKindStackBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> ComRecvTypeModmapKindStackBuilder<()> {
            ComRecvTypeModmapKindStackBuilder(())
        }

        #[allow(clippy::too_many_arguments)]
        pub fn create(builder: &mut ::planus::Builder) -> ::planus::Offset<Self> {
            let table_writer: ::planus::table_writer::TableWriter<4> =
                ::core::default::Default::default();
            unsafe {
                table_writer.finish(builder, |_table_writer| {});
            }
            builder.current_offset()
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRecvTypeModmapKindStack>>
        for ComRecvTypeModmapKindStack
    {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeModmapKindStack> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRecvTypeModmapKindStack>>
        for ComRecvTypeModmapKindStack
    {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRecvTypeModmapKindStack>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRecvTypeModmapKindStack> for ComRecvTypeModmapKindStack {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeModmapKindStack> {
            ComRecvTypeModmapKindStack::create(builder)
        }
    }

    /// Builder for serializing an instance of the [ComRecvTypeModmapKindStack] type.
    ///
    /// Can be created using the [ComRecvTypeModmapKindStack::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct ComRecvTypeModmapKindStackBuilder<State>(State);

    impl ComRecvTypeModmapKindStackBuilder<()> {
        /// Finish writing the builder to get an [Offset](::planus::Offset) to a serialized [ComRecvTypeModmapKindStack].
        #[inline]
        pub fn finish(
            self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeModmapKindStack>
        where
            Self: ::planus::WriteAsOffset<ComRecvTypeModmapKindStack>,
        {
            ::planus::WriteAsOffset::prepare(&self, builder)
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRecvTypeModmapKindStack>>
        for ComRecvTypeModmapKindStackBuilder<()>
    {
        type Prepared = ::planus::Offset<ComRecvTypeModmapKindStack>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeModmapKindStack> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRecvTypeModmapKindStack>>
        for ComRecvTypeModmapKindStackBuilder<()>
    {
        type Prepared = ::planus::Offset<ComRecvTypeModmapKindStack>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRecvTypeModmapKindStack>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRecvTypeModmapKindStack> for ComRecvTypeModmapKindStackBuilder<()> {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeModmapKindStack> {
            ComRecvTypeModmapKindStack::create(builder)
        }
    }

    /// Reference to a deserialized [ComRecvTypeModmapKindStack].
    #[derive(Copy, Clone)]
    pub struct ComRecvTypeModmapKindStackRef<'a>(
        #[allow(dead_code)] ::planus::table_reader::Table<'a>,
    );

    impl<'a> ComRecvTypeModmapKindStackRef<'a> {}

    impl<'a> ::core::fmt::Debug for ComRecvTypeModmapKindStackRef<'a> {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            let mut f = f.debug_struct("ComRecvTypeModmapKindStackRef");

            f.finish()
        }
    }

    impl<'a> ::core::convert::TryFrom<ComRecvTypeModmapKindStackRef<'a>>
        for ComRecvTypeModmapKindStack
    {
        type Error = ::planus::Error;

        fn try_from(_value: ComRecvTypeModmapKindStackRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(Self {})
        }
    }

    impl<'a> ::planus::TableRead<'a> for ComRecvTypeModmapKindStackRef<'a> {
        #[inline]
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            ::core::result::Result::Ok(Self(::planus::table_reader::Table::from_buffer(
                buffer, offset,
            )?))
        }
    }

    impl<'a> ::planus::VectorReadInner<'a> for ComRecvTypeModmapKindStackRef<'a> {
        type Error = ::planus::Error;
        const STRIDE: usize = 4;

        unsafe fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(buffer, offset).map_err(|error_kind| {
                error_kind.with_error_location(
                    "[ComRecvTypeModmapKindStackRef]",
                    "get",
                    buffer.offset_from_start,
                )
            })
        }
    }

    /// # Safety
    /// The planus compiler generates implementations that initialize
    /// the bytes in `write_values`.
    unsafe impl ::planus::VectorWrite<::planus::Offset<ComRecvTypeModmapKindStack>>
        for ComRecvTypeModmapKindStack
    {
        type Value = ::planus::Offset<ComRecvTypeModmapKindStack>;
        const STRIDE: usize = 4;
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> Self::Value {
            ::planus::WriteAs::prepare(self, builder)
        }

        #[inline]
        unsafe fn write_values(
            values: &[::planus::Offset<ComRecvTypeModmapKindStack>],
            bytes: *mut ::core::mem::MaybeUninit<u8>,
            buffer_position: u32,
        ) {
            let bytes = bytes as *mut [::core::mem::MaybeUninit<u8>; 4];
            for (i, v) in ::core::iter::Iterator::enumerate(values.iter()) {
                ::planus::WriteAsPrimitive::write(
                    v,
                    ::planus::Cursor::new(unsafe { &mut *bytes.add(i) }),
                    buffer_position - (Self::STRIDE * i) as u32,
                );
            }
        }
    }

    impl<'a> ::planus::ReadAsRoot<'a> for ComRecvTypeModmapKindStackRef<'a> {
        fn read_as_root(slice: &'a [u8]) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(
                ::planus::SliceWithStartOffset {
                    buffer: slice,
                    offset_from_start: 0,
                },
                0,
            )
            .map_err(|error_kind| {
                error_kind.with_error_location("[ComRecvTypeModmapKindStackRef]", "read_as_root", 0)
            })
        }
    }

    /// The table `ComRecvTypeModmapKindHeap`
    ///
    /// Generated from these locations:
    /// * Table `ComRecvTypeModmapKindHeap` in the file `fbs:51`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct ComRecvTypeModmapKindHeap {}

    #[allow(clippy::derivable_impls)]
    impl ::core::default::Default for ComRecvTypeModmapKindHeap {
        fn default() -> Self {
            Self {}
        }
    }

    impl ComRecvTypeModmapKindHeap {
        /// Creates a [ComRecvTypeModmapKindHeapBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> ComRecvTypeModmapKindHeapBuilder<()> {
            ComRecvTypeModmapKindHeapBuilder(())
        }

        #[allow(clippy::too_many_arguments)]
        pub fn create(builder: &mut ::planus::Builder) -> ::planus::Offset<Self> {
            let table_writer: ::planus::table_writer::TableWriter<4> =
                ::core::default::Default::default();
            unsafe {
                table_writer.finish(builder, |_table_writer| {});
            }
            builder.current_offset()
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRecvTypeModmapKindHeap>> for ComRecvTypeModmapKindHeap {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeModmapKindHeap> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRecvTypeModmapKindHeap>>
        for ComRecvTypeModmapKindHeap
    {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRecvTypeModmapKindHeap>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRecvTypeModmapKindHeap> for ComRecvTypeModmapKindHeap {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeModmapKindHeap> {
            ComRecvTypeModmapKindHeap::create(builder)
        }
    }

    /// Builder for serializing an instance of the [ComRecvTypeModmapKindHeap] type.
    ///
    /// Can be created using the [ComRecvTypeModmapKindHeap::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct ComRecvTypeModmapKindHeapBuilder<State>(State);

    impl ComRecvTypeModmapKindHeapBuilder<()> {
        /// Finish writing the builder to get an [Offset](::planus::Offset) to a serialized [ComRecvTypeModmapKindHeap].
        #[inline]
        pub fn finish(
            self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeModmapKindHeap>
        where
            Self: ::planus::WriteAsOffset<ComRecvTypeModmapKindHeap>,
        {
            ::planus::WriteAsOffset::prepare(&self, builder)
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRecvTypeModmapKindHeap>>
        for ComRecvTypeModmapKindHeapBuilder<()>
    {
        type Prepared = ::planus::Offset<ComRecvTypeModmapKindHeap>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeModmapKindHeap> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRecvTypeModmapKindHeap>>
        for ComRecvTypeModmapKindHeapBuilder<()>
    {
        type Prepared = ::planus::Offset<ComRecvTypeModmapKindHeap>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRecvTypeModmapKindHeap>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRecvTypeModmapKindHeap> for ComRecvTypeModmapKindHeapBuilder<()> {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeModmapKindHeap> {
            ComRecvTypeModmapKindHeap::create(builder)
        }
    }

    /// Reference to a deserialized [ComRecvTypeModmapKindHeap].
    #[derive(Copy, Clone)]
    pub struct ComRecvTypeModmapKindHeapRef<'a>(
        #[allow(dead_code)] ::planus::table_reader::Table<'a>,
    );

    impl<'a> ComRecvTypeModmapKindHeapRef<'a> {}

    impl<'a> ::core::fmt::Debug for ComRecvTypeModmapKindHeapRef<'a> {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            let mut f = f.debug_struct("ComRecvTypeModmapKindHeapRef");

            f.finish()
        }
    }

    impl<'a> ::core::convert::TryFrom<ComRecvTypeModmapKindHeapRef<'a>> for ComRecvTypeModmapKindHeap {
        type Error = ::planus::Error;

        fn try_from(_value: ComRecvTypeModmapKindHeapRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(Self {})
        }
    }

    impl<'a> ::planus::TableRead<'a> for ComRecvTypeModmapKindHeapRef<'a> {
        #[inline]
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            ::core::result::Result::Ok(Self(::planus::table_reader::Table::from_buffer(
                buffer, offset,
            )?))
        }
    }

    impl<'a> ::planus::VectorReadInner<'a> for ComRecvTypeModmapKindHeapRef<'a> {
        type Error = ::planus::Error;
        const STRIDE: usize = 4;

        unsafe fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(buffer, offset).map_err(|error_kind| {
                error_kind.with_error_location(
                    "[ComRecvTypeModmapKindHeapRef]",
                    "get",
                    buffer.offset_from_start,
                )
            })
        }
    }

    /// # Safety
    /// The planus compiler generates implementations that initialize
    /// the bytes in `write_values`.
    unsafe impl ::planus::VectorWrite<::planus::Offset<ComRecvTypeModmapKindHeap>>
        for ComRecvTypeModmapKindHeap
    {
        type Value = ::planus::Offset<ComRecvTypeModmapKindHeap>;
        const STRIDE: usize = 4;
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> Self::Value {
            ::planus::WriteAs::prepare(self, builder)
        }

        #[inline]
        unsafe fn write_values(
            values: &[::planus::Offset<ComRecvTypeModmapKindHeap>],
            bytes: *mut ::core::mem::MaybeUninit<u8>,
            buffer_position: u32,
        ) {
            let bytes = bytes as *mut [::core::mem::MaybeUninit<u8>; 4];
            for (i, v) in ::core::iter::Iterator::enumerate(values.iter()) {
                ::planus::WriteAsPrimitive::write(
                    v,
                    ::planus::Cursor::new(unsafe { &mut *bytes.add(i) }),
                    buffer_position - (Self::STRIDE * i) as u32,
                );
            }
        }
    }

    impl<'a> ::planus::ReadAsRoot<'a> for ComRecvTypeModmapKindHeapRef<'a> {
        fn read_as_root(slice: &'a [u8]) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(
                ::planus::SliceWithStartOffset {
                    buffer: slice,
                    offset_from_start: 0,
                },
                0,
            )
            .map_err(|error_kind| {
                error_kind.with_error_location("[ComRecvTypeModmapKindHeapRef]", "read_as_root", 0)
            })
        }
    }

    /// The table `ComRecvTypeModmapKindFile`
    ///
    /// Generated from these locations:
    /// * Table `ComRecvTypeModmapKindFile` in the file `fbs:52`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct ComRecvTypeModmapKindFile {
        /// The field `name_maybe` in the table `ComRecvTypeModmapKindFile`
        pub name_maybe: ::planus::alloc::vec::Vec<::planus::alloc::string::String>,
    }

    #[allow(clippy::derivable_impls)]
    impl ::core::default::Default for ComRecvTypeModmapKindFile {
        fn default() -> Self {
            Self {
                name_maybe: ::core::default::Default::default(),
            }
        }
    }

    impl ComRecvTypeModmapKindFile {
        /// Creates a [ComRecvTypeModmapKindFileBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> ComRecvTypeModmapKindFileBuilder<()> {
            ComRecvTypeModmapKindFileBuilder(())
        }

        #[allow(clippy::too_many_arguments)]
        pub fn create(
            builder: &mut ::planus::Builder,
            field_name_maybe: impl ::planus::WriteAs<::planus::Offset<[::planus::Offset<str>]>>,
        ) -> ::planus::Offset<Self> {
            let prepared_name_maybe = field_name_maybe.prepare(builder);

            let mut table_writer: ::planus::table_writer::TableWriter<6> =
                ::core::default::Default::default();
            table_writer.write_entry::<::planus::Offset<[::planus::Offset<str>]>>(0);

            unsafe {
                table_writer.finish(builder, |object_writer| {
                    object_writer.write::<_, _, 4>(&prepared_name_maybe);
                });
            }
            builder.current_offset()
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRecvTypeModmapKindFile>> for ComRecvTypeModmapKindFile {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeModmapKindFile> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRecvTypeModmapKindFile>>
        for ComRecvTypeModmapKindFile
    {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRecvTypeModmapKindFile>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRecvTypeModmapKindFile> for ComRecvTypeModmapKindFile {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeModmapKindFile> {
            ComRecvTypeModmapKindFile::create(builder, &self.name_maybe)
        }
    }

    /// Builder for serializing an instance of the [ComRecvTypeModmapKindFile] type.
    ///
    /// Can be created using the [ComRecvTypeModmapKindFile::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct ComRecvTypeModmapKindFileBuilder<State>(State);

    impl ComRecvTypeModmapKindFileBuilder<()> {
        /// Setter for the [`name_maybe` field](ComRecvTypeModmapKindFile#structfield.name_maybe).
        #[inline]
        #[allow(clippy::type_complexity)]
        pub fn name_maybe<T0>(self, value: T0) -> ComRecvTypeModmapKindFileBuilder<(T0,)>
        where
            T0: ::planus::WriteAs<::planus::Offset<[::planus::Offset<str>]>>,
        {
            ComRecvTypeModmapKindFileBuilder((value,))
        }
    }

    impl<T0> ComRecvTypeModmapKindFileBuilder<(T0,)> {
        /// Finish writing the builder to get an [Offset](::planus::Offset) to a serialized [ComRecvTypeModmapKindFile].
        #[inline]
        pub fn finish(
            self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeModmapKindFile>
        where
            Self: ::planus::WriteAsOffset<ComRecvTypeModmapKindFile>,
        {
            ::planus::WriteAsOffset::prepare(&self, builder)
        }
    }

    impl<T0: ::planus::WriteAs<::planus::Offset<[::planus::Offset<str>]>>>
        ::planus::WriteAs<::planus::Offset<ComRecvTypeModmapKindFile>>
        for ComRecvTypeModmapKindFileBuilder<(T0,)>
    {
        type Prepared = ::planus::Offset<ComRecvTypeModmapKindFile>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeModmapKindFile> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl<T0: ::planus::WriteAs<::planus::Offset<[::planus::Offset<str>]>>>
        ::planus::WriteAsOptional<::planus::Offset<ComRecvTypeModmapKindFile>>
        for ComRecvTypeModmapKindFileBuilder<(T0,)>
    {
        type Prepared = ::planus::Offset<ComRecvTypeModmapKindFile>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRecvTypeModmapKindFile>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl<T0: ::planus::WriteAs<::planus::Offset<[::planus::Offset<str>]>>>
        ::planus::WriteAsOffset<ComRecvTypeModmapKindFile>
        for ComRecvTypeModmapKindFileBuilder<(T0,)>
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeModmapKindFile> {
            let (v0,) = &self.0;
            ComRecvTypeModmapKindFile::create(builder, v0)
        }
    }

    /// Reference to a deserialized [ComRecvTypeModmapKindFile].
    #[derive(Copy, Clone)]
    pub struct ComRecvTypeModmapKindFileRef<'a>(
        #[allow(dead_code)] ::planus::table_reader::Table<'a>,
    );

    impl<'a> ComRecvTypeModmapKindFileRef<'a> {
        /// Getter for the [`name_maybe` field](ComRecvTypeModmapKindFile#structfield.name_maybe).
        #[inline]
        pub fn name_maybe(
            &self,
        ) -> ::planus::Result<::planus::Vector<'a, ::planus::Result<&'a ::core::primitive::str>>>
        {
            self.0
                .access_required(0, "ComRecvTypeModmapKindFile", "name_maybe")
        }
    }

    impl<'a> ::core::fmt::Debug for ComRecvTypeModmapKindFileRef<'a> {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            let mut f = f.debug_struct("ComRecvTypeModmapKindFileRef");
            f.field("name_maybe", &self.name_maybe());
            f.finish()
        }
    }

    impl<'a> ::core::convert::TryFrom<ComRecvTypeModmapKindFileRef<'a>> for ComRecvTypeModmapKindFile {
        type Error = ::planus::Error;

        #[allow(unreachable_code)]
        fn try_from(value: ComRecvTypeModmapKindFileRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(Self {
                name_maybe: value.name_maybe()?.to_vec_result()?,
            })
        }
    }

    impl<'a> ::planus::TableRead<'a> for ComRecvTypeModmapKindFileRef<'a> {
        #[inline]
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            ::core::result::Result::Ok(Self(::planus::table_reader::Table::from_buffer(
                buffer, offset,
            )?))
        }
    }

    impl<'a> ::planus::VectorReadInner<'a> for ComRecvTypeModmapKindFileRef<'a> {
        type Error = ::planus::Error;
        const STRIDE: usize = 4;

        unsafe fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(buffer, offset).map_err(|error_kind| {
                error_kind.with_error_location(
                    "[ComRecvTypeModmapKindFileRef]",
                    "get",
                    buffer.offset_from_start,
                )
            })
        }
    }

    /// # Safety
    /// The planus compiler generates implementations that initialize
    /// the bytes in `write_values`.
    unsafe impl ::planus::VectorWrite<::planus::Offset<ComRecvTypeModmapKindFile>>
        for ComRecvTypeModmapKindFile
    {
        type Value = ::planus::Offset<ComRecvTypeModmapKindFile>;
        const STRIDE: usize = 4;
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> Self::Value {
            ::planus::WriteAs::prepare(self, builder)
        }

        #[inline]
        unsafe fn write_values(
            values: &[::planus::Offset<ComRecvTypeModmapKindFile>],
            bytes: *mut ::core::mem::MaybeUninit<u8>,
            buffer_position: u32,
        ) {
            let bytes = bytes as *mut [::core::mem::MaybeUninit<u8>; 4];
            for (i, v) in ::core::iter::Iterator::enumerate(values.iter()) {
                ::planus::WriteAsPrimitive::write(
                    v,
                    ::planus::Cursor::new(unsafe { &mut *bytes.add(i) }),
                    buffer_position - (Self::STRIDE * i) as u32,
                );
            }
        }
    }

    impl<'a> ::planus::ReadAsRoot<'a> for ComRecvTypeModmapKindFileRef<'a> {
        fn read_as_root(slice: &'a [u8]) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(
                ::planus::SliceWithStartOffset {
                    buffer: slice,
                    offset_from_start: 0,
                },
                0,
            )
            .map_err(|error_kind| {
                error_kind.with_error_location("[ComRecvTypeModmapKindFileRef]", "read_as_root", 0)
            })
        }
    }

    /// The table `ComRecvTypeModmapKindUnknown`
    ///
    /// Generated from these locations:
    /// * Table `ComRecvTypeModmapKindUnknown` in the file `fbs:53`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct ComRecvTypeModmapKindUnknown {}

    #[allow(clippy::derivable_impls)]
    impl ::core::default::Default for ComRecvTypeModmapKindUnknown {
        fn default() -> Self {
            Self {}
        }
    }

    impl ComRecvTypeModmapKindUnknown {
        /// Creates a [ComRecvTypeModmapKindUnknownBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> ComRecvTypeModmapKindUnknownBuilder<()> {
            ComRecvTypeModmapKindUnknownBuilder(())
        }

        #[allow(clippy::too_many_arguments)]
        pub fn create(builder: &mut ::planus::Builder) -> ::planus::Offset<Self> {
            let table_writer: ::planus::table_writer::TableWriter<4> =
                ::core::default::Default::default();
            unsafe {
                table_writer.finish(builder, |_table_writer| {});
            }
            builder.current_offset()
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRecvTypeModmapKindUnknown>>
        for ComRecvTypeModmapKindUnknown
    {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeModmapKindUnknown> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRecvTypeModmapKindUnknown>>
        for ComRecvTypeModmapKindUnknown
    {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRecvTypeModmapKindUnknown>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRecvTypeModmapKindUnknown> for ComRecvTypeModmapKindUnknown {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeModmapKindUnknown> {
            ComRecvTypeModmapKindUnknown::create(builder)
        }
    }

    /// Builder for serializing an instance of the [ComRecvTypeModmapKindUnknown] type.
    ///
    /// Can be created using the [ComRecvTypeModmapKindUnknown::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct ComRecvTypeModmapKindUnknownBuilder<State>(State);

    impl ComRecvTypeModmapKindUnknownBuilder<()> {
        /// Finish writing the builder to get an [Offset](::planus::Offset) to a serialized [ComRecvTypeModmapKindUnknown].
        #[inline]
        pub fn finish(
            self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeModmapKindUnknown>
        where
            Self: ::planus::WriteAsOffset<ComRecvTypeModmapKindUnknown>,
        {
            ::planus::WriteAsOffset::prepare(&self, builder)
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRecvTypeModmapKindUnknown>>
        for ComRecvTypeModmapKindUnknownBuilder<()>
    {
        type Prepared = ::planus::Offset<ComRecvTypeModmapKindUnknown>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeModmapKindUnknown> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRecvTypeModmapKindUnknown>>
        for ComRecvTypeModmapKindUnknownBuilder<()>
    {
        type Prepared = ::planus::Offset<ComRecvTypeModmapKindUnknown>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRecvTypeModmapKindUnknown>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRecvTypeModmapKindUnknown>
        for ComRecvTypeModmapKindUnknownBuilder<()>
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeModmapKindUnknown> {
            ComRecvTypeModmapKindUnknown::create(builder)
        }
    }

    /// Reference to a deserialized [ComRecvTypeModmapKindUnknown].
    #[derive(Copy, Clone)]
    pub struct ComRecvTypeModmapKindUnknownRef<'a>(
        #[allow(dead_code)] ::planus::table_reader::Table<'a>,
    );

    impl<'a> ComRecvTypeModmapKindUnknownRef<'a> {}

    impl<'a> ::core::fmt::Debug for ComRecvTypeModmapKindUnknownRef<'a> {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            let mut f = f.debug_struct("ComRecvTypeModmapKindUnknownRef");

            f.finish()
        }
    }

    impl<'a> ::core::convert::TryFrom<ComRecvTypeModmapKindUnknownRef<'a>>
        for ComRecvTypeModmapKindUnknown
    {
        type Error = ::planus::Error;

        fn try_from(_value: ComRecvTypeModmapKindUnknownRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(Self {})
        }
    }

    impl<'a> ::planus::TableRead<'a> for ComRecvTypeModmapKindUnknownRef<'a> {
        #[inline]
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            ::core::result::Result::Ok(Self(::planus::table_reader::Table::from_buffer(
                buffer, offset,
            )?))
        }
    }

    impl<'a> ::planus::VectorReadInner<'a> for ComRecvTypeModmapKindUnknownRef<'a> {
        type Error = ::planus::Error;
        const STRIDE: usize = 4;

        unsafe fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(buffer, offset).map_err(|error_kind| {
                error_kind.with_error_location(
                    "[ComRecvTypeModmapKindUnknownRef]",
                    "get",
                    buffer.offset_from_start,
                )
            })
        }
    }

    /// # Safety
    /// The planus compiler generates implementations that initialize
    /// the bytes in `write_values`.
    unsafe impl ::planus::VectorWrite<::planus::Offset<ComRecvTypeModmapKindUnknown>>
        for ComRecvTypeModmapKindUnknown
    {
        type Value = ::planus::Offset<ComRecvTypeModmapKindUnknown>;
        const STRIDE: usize = 4;
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> Self::Value {
            ::planus::WriteAs::prepare(self, builder)
        }

        #[inline]
        unsafe fn write_values(
            values: &[::planus::Offset<ComRecvTypeModmapKindUnknown>],
            bytes: *mut ::core::mem::MaybeUninit<u8>,
            buffer_position: u32,
        ) {
            let bytes = bytes as *mut [::core::mem::MaybeUninit<u8>; 4];
            for (i, v) in ::core::iter::Iterator::enumerate(values.iter()) {
                ::planus::WriteAsPrimitive::write(
                    v,
                    ::planus::Cursor::new(unsafe { &mut *bytes.add(i) }),
                    buffer_position - (Self::STRIDE * i) as u32,
                );
            }
        }
    }

    impl<'a> ::planus::ReadAsRoot<'a> for ComRecvTypeModmapKindUnknownRef<'a> {
        fn read_as_root(slice: &'a [u8]) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(
                ::planus::SliceWithStartOffset {
                    buffer: slice,
                    offset_from_start: 0,
                },
                0,
            )
            .map_err(|error_kind| {
                error_kind.with_error_location(
                    "[ComRecvTypeModmapKindUnknownRef]",
                    "read_as_root",
                    0,
                )
            })
        }
    }

    /// The table `ComRecvTypeTaskdValue`
    ///
    /// Generated from these locations:
    /// * Table `ComRecvTypeTaskdValue` in the file `fbs:54`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct ComRecvTypeTaskdValue {
        /// The field `type_one` in the table `ComRecvTypeTaskdValue`
        pub type_one: ::planus::alloc::vec::Vec<self::ComRecvTypeTaskdType>,
    }

    #[allow(clippy::derivable_impls)]
    impl ::core::default::Default for ComRecvTypeTaskdValue {
        fn default() -> Self {
            Self {
                type_one: ::core::default::Default::default(),
            }
        }
    }

    impl ComRecvTypeTaskdValue {
        /// Creates a [ComRecvTypeTaskdValueBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> ComRecvTypeTaskdValueBuilder<()> {
            ComRecvTypeTaskdValueBuilder(())
        }

        #[allow(clippy::too_many_arguments)]
        pub fn create(
            builder: &mut ::planus::Builder,
            field_type_one: impl ::planus::WriteAsUnionVector<self::ComRecvTypeTaskdType>,
        ) -> ::planus::Offset<Self> {
            let prepared_type_one = field_type_one.prepare(builder);

            let mut table_writer: ::planus::table_writer::TableWriter<8> =
                ::core::default::Default::default();
            table_writer.write_entry::<::planus::Offset<[u8]>>(0);
            table_writer
                .write_entry::<::planus::Offset<[::planus::Offset<self::ComRecvTypeTaskdType>]>>(1);

            unsafe {
                table_writer.finish(builder, |object_writer| {
                    object_writer.write::<_, _, 4>(&prepared_type_one.tags_offset());
                    object_writer.write::<_, _, 4>(&prepared_type_one.values_offset());
                });
            }
            builder.current_offset()
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRecvTypeTaskdValue>> for ComRecvTypeTaskdValue {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeTaskdValue> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRecvTypeTaskdValue>> for ComRecvTypeTaskdValue {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRecvTypeTaskdValue>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRecvTypeTaskdValue> for ComRecvTypeTaskdValue {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeTaskdValue> {
            ComRecvTypeTaskdValue::create(builder, &self.type_one)
        }
    }

    /// Builder for serializing an instance of the [ComRecvTypeTaskdValue] type.
    ///
    /// Can be created using the [ComRecvTypeTaskdValue::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct ComRecvTypeTaskdValueBuilder<State>(State);

    impl ComRecvTypeTaskdValueBuilder<()> {
        /// Setter for the [`type_one` field](ComRecvTypeTaskdValue#structfield.type_one).
        #[inline]
        #[allow(clippy::type_complexity)]
        pub fn type_one<T0>(self, value: T0) -> ComRecvTypeTaskdValueBuilder<(T0,)>
        where
            T0: ::planus::WriteAsUnionVector<self::ComRecvTypeTaskdType>,
        {
            ComRecvTypeTaskdValueBuilder((value,))
        }
    }

    impl<T0> ComRecvTypeTaskdValueBuilder<(T0,)> {
        /// Finish writing the builder to get an [Offset](::planus::Offset) to a serialized [ComRecvTypeTaskdValue].
        #[inline]
        pub fn finish(
            self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeTaskdValue>
        where
            Self: ::planus::WriteAsOffset<ComRecvTypeTaskdValue>,
        {
            ::planus::WriteAsOffset::prepare(&self, builder)
        }
    }

    impl<T0: ::planus::WriteAsUnionVector<self::ComRecvTypeTaskdType>>
        ::planus::WriteAs<::planus::Offset<ComRecvTypeTaskdValue>>
        for ComRecvTypeTaskdValueBuilder<(T0,)>
    {
        type Prepared = ::planus::Offset<ComRecvTypeTaskdValue>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeTaskdValue> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl<T0: ::planus::WriteAsUnionVector<self::ComRecvTypeTaskdType>>
        ::planus::WriteAsOptional<::planus::Offset<ComRecvTypeTaskdValue>>
        for ComRecvTypeTaskdValueBuilder<(T0,)>
    {
        type Prepared = ::planus::Offset<ComRecvTypeTaskdValue>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRecvTypeTaskdValue>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl<T0: ::planus::WriteAsUnionVector<self::ComRecvTypeTaskdType>>
        ::planus::WriteAsOffset<ComRecvTypeTaskdValue> for ComRecvTypeTaskdValueBuilder<(T0,)>
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeTaskdValue> {
            let (v0,) = &self.0;
            ComRecvTypeTaskdValue::create(builder, v0)
        }
    }

    /// Reference to a deserialized [ComRecvTypeTaskdValue].
    #[derive(Copy, Clone)]
    pub struct ComRecvTypeTaskdValueRef<'a>(#[allow(dead_code)] ::planus::table_reader::Table<'a>);

    impl<'a> ComRecvTypeTaskdValueRef<'a> {
        /// Getter for the [`type_one` field](ComRecvTypeTaskdValue#structfield.type_one).
        #[inline]
        pub fn type_one(
            &self,
        ) -> ::planus::Result<::planus::UnionVector<'a, self::ComRecvTypeTaskdTypeRef<'a>>>
        {
            self.0
                .access_union_vector_required(0, "ComRecvTypeTaskdValue", "type_one")
        }
    }

    impl<'a> ::core::fmt::Debug for ComRecvTypeTaskdValueRef<'a> {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            let mut f = f.debug_struct("ComRecvTypeTaskdValueRef");
            f.field("type_one", &self.type_one());
            f.finish()
        }
    }

    impl<'a> ::core::convert::TryFrom<ComRecvTypeTaskdValueRef<'a>> for ComRecvTypeTaskdValue {
        type Error = ::planus::Error;

        #[allow(unreachable_code)]
        fn try_from(value: ComRecvTypeTaskdValueRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(Self {
                type_one: value.type_one()?.to_vec()?,
            })
        }
    }

    impl<'a> ::planus::TableRead<'a> for ComRecvTypeTaskdValueRef<'a> {
        #[inline]
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            ::core::result::Result::Ok(Self(::planus::table_reader::Table::from_buffer(
                buffer, offset,
            )?))
        }
    }

    impl<'a> ::planus::VectorReadInner<'a> for ComRecvTypeTaskdValueRef<'a> {
        type Error = ::planus::Error;
        const STRIDE: usize = 4;

        unsafe fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(buffer, offset).map_err(|error_kind| {
                error_kind.with_error_location(
                    "[ComRecvTypeTaskdValueRef]",
                    "get",
                    buffer.offset_from_start,
                )
            })
        }
    }

    /// # Safety
    /// The planus compiler generates implementations that initialize
    /// the bytes in `write_values`.
    unsafe impl ::planus::VectorWrite<::planus::Offset<ComRecvTypeTaskdValue>>
        for ComRecvTypeTaskdValue
    {
        type Value = ::planus::Offset<ComRecvTypeTaskdValue>;
        const STRIDE: usize = 4;
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> Self::Value {
            ::planus::WriteAs::prepare(self, builder)
        }

        #[inline]
        unsafe fn write_values(
            values: &[::planus::Offset<ComRecvTypeTaskdValue>],
            bytes: *mut ::core::mem::MaybeUninit<u8>,
            buffer_position: u32,
        ) {
            let bytes = bytes as *mut [::core::mem::MaybeUninit<u8>; 4];
            for (i, v) in ::core::iter::Iterator::enumerate(values.iter()) {
                ::planus::WriteAsPrimitive::write(
                    v,
                    ::planus::Cursor::new(unsafe { &mut *bytes.add(i) }),
                    buffer_position - (Self::STRIDE * i) as u32,
                );
            }
        }
    }

    impl<'a> ::planus::ReadAsRoot<'a> for ComRecvTypeTaskdValueRef<'a> {
        fn read_as_root(slice: &'a [u8]) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(
                ::planus::SliceWithStartOffset {
                    buffer: slice,
                    offset_from_start: 0,
                },
                0,
            )
            .map_err(|error_kind| {
                error_kind.with_error_location("[ComRecvTypeTaskdValueRef]", "read_as_root", 0)
            })
        }
    }

    /// The union `ComRecvTypeTaskdType`
    ///
    /// Generated from these locations:
    /// * Union `ComRecvTypeTaskdType` in the file `fbs:55`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub enum ComRecvTypeTaskdType {
        /// The variant of type `ComRecvTypeTaskdTypeUpdated` in the union `ComRecvTypeTaskdType`
        ComRecvTypeTaskdTypeUpdated(::planus::alloc::boxed::Box<self::ComRecvTypeTaskdTypeUpdated>),

        /// The variant of type `ComRecvTypeTaskdTypeSame` in the union `ComRecvTypeTaskdType`
        ComRecvTypeTaskdTypeSame(::planus::alloc::boxed::Box<self::ComRecvTypeTaskdTypeSame>),

        /// The variant of type `ComRecvTypeTaskdTypeNone` in the union `ComRecvTypeTaskdType`
        ComRecvTypeTaskdTypeNone(::planus::alloc::boxed::Box<self::ComRecvTypeTaskdTypeNone>),
    }

    impl ComRecvTypeTaskdType {
        /// Creates a [ComRecvTypeTaskdTypeBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> ComRecvTypeTaskdTypeBuilder<::planus::Uninitialized> {
            ComRecvTypeTaskdTypeBuilder(::planus::Uninitialized)
        }

        #[inline]
        pub fn create_com_recv_type_taskd_type_updated(
            builder: &mut ::planus::Builder,
            value: impl ::planus::WriteAsOffset<self::ComRecvTypeTaskdTypeUpdated>,
        ) -> ::planus::UnionOffset<Self> {
            ::planus::UnionOffset::new(1, value.prepare(builder).downcast())
        }

        #[inline]
        pub fn create_com_recv_type_taskd_type_same(
            builder: &mut ::planus::Builder,
            value: impl ::planus::WriteAsOffset<self::ComRecvTypeTaskdTypeSame>,
        ) -> ::planus::UnionOffset<Self> {
            ::planus::UnionOffset::new(2, value.prepare(builder).downcast())
        }

        #[inline]
        pub fn create_com_recv_type_taskd_type_none(
            builder: &mut ::planus::Builder,
            value: impl ::planus::WriteAsOffset<self::ComRecvTypeTaskdTypeNone>,
        ) -> ::planus::UnionOffset<Self> {
            ::planus::UnionOffset::new(3, value.prepare(builder).downcast())
        }
    }

    impl ::planus::WriteAsUnion<ComRecvTypeTaskdType> for ComRecvTypeTaskdType {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::UnionOffset<Self> {
            match self {
                Self::ComRecvTypeTaskdTypeUpdated(value) => {
                    Self::create_com_recv_type_taskd_type_updated(builder, value)
                }
                Self::ComRecvTypeTaskdTypeSame(value) => {
                    Self::create_com_recv_type_taskd_type_same(builder, value)
                }
                Self::ComRecvTypeTaskdTypeNone(value) => {
                    Self::create_com_recv_type_taskd_type_none(builder, value)
                }
            }
        }
    }

    impl ::planus::WriteAsOptionalUnion<ComRecvTypeTaskdType> for ComRecvTypeTaskdType {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::UnionOffset<Self>> {
            ::core::option::Option::Some(::planus::WriteAsUnion::prepare(self, builder))
        }
    }

    /// Builder for serializing an instance of the [ComRecvTypeTaskdType] type.
    ///
    /// Can be created using the [ComRecvTypeTaskdType::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct ComRecvTypeTaskdTypeBuilder<T>(T);

    impl ComRecvTypeTaskdTypeBuilder<::planus::Uninitialized> {
        /// Creates an instance of the [`ComRecvTypeTaskdTypeUpdated` variant](ComRecvTypeTaskdType#variant.ComRecvTypeTaskdTypeUpdated).
        #[inline]
        pub fn com_recv_type_taskd_type_updated<T>(
            self,
            value: T,
        ) -> ComRecvTypeTaskdTypeBuilder<::planus::Initialized<1, T>>
        where
            T: ::planus::WriteAsOffset<self::ComRecvTypeTaskdTypeUpdated>,
        {
            ComRecvTypeTaskdTypeBuilder(::planus::Initialized(value))
        }

        /// Creates an instance of the [`ComRecvTypeTaskdTypeSame` variant](ComRecvTypeTaskdType#variant.ComRecvTypeTaskdTypeSame).
        #[inline]
        pub fn com_recv_type_taskd_type_same<T>(
            self,
            value: T,
        ) -> ComRecvTypeTaskdTypeBuilder<::planus::Initialized<2, T>>
        where
            T: ::planus::WriteAsOffset<self::ComRecvTypeTaskdTypeSame>,
        {
            ComRecvTypeTaskdTypeBuilder(::planus::Initialized(value))
        }

        /// Creates an instance of the [`ComRecvTypeTaskdTypeNone` variant](ComRecvTypeTaskdType#variant.ComRecvTypeTaskdTypeNone).
        #[inline]
        pub fn com_recv_type_taskd_type_none<T>(
            self,
            value: T,
        ) -> ComRecvTypeTaskdTypeBuilder<::planus::Initialized<3, T>>
        where
            T: ::planus::WriteAsOffset<self::ComRecvTypeTaskdTypeNone>,
        {
            ComRecvTypeTaskdTypeBuilder(::planus::Initialized(value))
        }
    }

    impl<const N: u8, T> ComRecvTypeTaskdTypeBuilder<::planus::Initialized<N, T>> {
        /// Finish writing the builder to get an [UnionOffset](::planus::UnionOffset) to a serialized [ComRecvTypeTaskdType].
        #[inline]
        pub fn finish(
            self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::UnionOffset<ComRecvTypeTaskdType>
        where
            Self: ::planus::WriteAsUnion<ComRecvTypeTaskdType>,
        {
            ::planus::WriteAsUnion::prepare(&self, builder)
        }
    }

    impl<T> ::planus::WriteAsUnion<ComRecvTypeTaskdType>
        for ComRecvTypeTaskdTypeBuilder<::planus::Initialized<1, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRecvTypeTaskdTypeUpdated>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::UnionOffset<ComRecvTypeTaskdType> {
            ::planus::UnionOffset::new(1, (self.0).0.prepare(builder).downcast())
        }
    }

    impl<T> ::planus::WriteAsOptionalUnion<ComRecvTypeTaskdType>
        for ComRecvTypeTaskdTypeBuilder<::planus::Initialized<1, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRecvTypeTaskdTypeUpdated>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::UnionOffset<ComRecvTypeTaskdType>> {
            ::core::option::Option::Some(::planus::WriteAsUnion::prepare(self, builder))
        }
    }
    impl<T> ::planus::WriteAsUnion<ComRecvTypeTaskdType>
        for ComRecvTypeTaskdTypeBuilder<::planus::Initialized<2, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRecvTypeTaskdTypeSame>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::UnionOffset<ComRecvTypeTaskdType> {
            ::planus::UnionOffset::new(2, (self.0).0.prepare(builder).downcast())
        }
    }

    impl<T> ::planus::WriteAsOptionalUnion<ComRecvTypeTaskdType>
        for ComRecvTypeTaskdTypeBuilder<::planus::Initialized<2, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRecvTypeTaskdTypeSame>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::UnionOffset<ComRecvTypeTaskdType>> {
            ::core::option::Option::Some(::planus::WriteAsUnion::prepare(self, builder))
        }
    }
    impl<T> ::planus::WriteAsUnion<ComRecvTypeTaskdType>
        for ComRecvTypeTaskdTypeBuilder<::planus::Initialized<3, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRecvTypeTaskdTypeNone>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::UnionOffset<ComRecvTypeTaskdType> {
            ::planus::UnionOffset::new(3, (self.0).0.prepare(builder).downcast())
        }
    }

    impl<T> ::planus::WriteAsOptionalUnion<ComRecvTypeTaskdType>
        for ComRecvTypeTaskdTypeBuilder<::planus::Initialized<3, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRecvTypeTaskdTypeNone>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::UnionOffset<ComRecvTypeTaskdType>> {
            ::core::option::Option::Some(::planus::WriteAsUnion::prepare(self, builder))
        }
    }

    /// Reference to a deserialized [ComRecvTypeTaskdType].
    #[derive(Copy, Clone, Debug)]
    pub enum ComRecvTypeTaskdTypeRef<'a> {
        ComRecvTypeTaskdTypeUpdated(self::ComRecvTypeTaskdTypeUpdatedRef<'a>),
        ComRecvTypeTaskdTypeSame(self::ComRecvTypeTaskdTypeSameRef<'a>),
        ComRecvTypeTaskdTypeNone(self::ComRecvTypeTaskdTypeNoneRef<'a>),
    }

    impl<'a> ::core::convert::TryFrom<ComRecvTypeTaskdTypeRef<'a>> for ComRecvTypeTaskdType {
        type Error = ::planus::Error;

        fn try_from(value: ComRecvTypeTaskdTypeRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(match value {
                ComRecvTypeTaskdTypeRef::ComRecvTypeTaskdTypeUpdated(value) => {
                    Self::ComRecvTypeTaskdTypeUpdated(::planus::alloc::boxed::Box::new(
                        ::core::convert::TryFrom::try_from(value)?,
                    ))
                }

                ComRecvTypeTaskdTypeRef::ComRecvTypeTaskdTypeSame(value) => {
                    Self::ComRecvTypeTaskdTypeSame(::planus::alloc::boxed::Box::new(
                        ::core::convert::TryFrom::try_from(value)?,
                    ))
                }

                ComRecvTypeTaskdTypeRef::ComRecvTypeTaskdTypeNone(value) => {
                    Self::ComRecvTypeTaskdTypeNone(::planus::alloc::boxed::Box::new(
                        ::core::convert::TryFrom::try_from(value)?,
                    ))
                }
            })
        }
    }

    impl<'a> ::planus::TableReadUnion<'a> for ComRecvTypeTaskdTypeRef<'a> {
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            tag: u8,
            field_offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            match tag {
                1 => ::core::result::Result::Ok(Self::ComRecvTypeTaskdTypeUpdated(
                    ::planus::TableRead::from_buffer(buffer, field_offset)?,
                )),
                2 => ::core::result::Result::Ok(Self::ComRecvTypeTaskdTypeSame(
                    ::planus::TableRead::from_buffer(buffer, field_offset)?,
                )),
                3 => ::core::result::Result::Ok(Self::ComRecvTypeTaskdTypeNone(
                    ::planus::TableRead::from_buffer(buffer, field_offset)?,
                )),
                _ => ::core::result::Result::Err(::planus::errors::ErrorKind::UnknownUnionTag {
                    tag,
                }),
            }
        }
    }

    impl<'a> ::planus::VectorReadUnion<'a> for ComRecvTypeTaskdTypeRef<'a> {
        const VECTOR_NAME: &'static str = "[ComRecvTypeTaskdTypeRef]";
    }

    /// The table `ComRecvTypeTaskdTypeUpdated`
    ///
    /// Generated from these locations:
    /// * Table `ComRecvTypeTaskdTypeUpdated` in the file `fbs:56`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct ComRecvTypeTaskdTypeUpdated {}

    #[allow(clippy::derivable_impls)]
    impl ::core::default::Default for ComRecvTypeTaskdTypeUpdated {
        fn default() -> Self {
            Self {}
        }
    }

    impl ComRecvTypeTaskdTypeUpdated {
        /// Creates a [ComRecvTypeTaskdTypeUpdatedBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> ComRecvTypeTaskdTypeUpdatedBuilder<()> {
            ComRecvTypeTaskdTypeUpdatedBuilder(())
        }

        #[allow(clippy::too_many_arguments)]
        pub fn create(builder: &mut ::planus::Builder) -> ::planus::Offset<Self> {
            let table_writer: ::planus::table_writer::TableWriter<4> =
                ::core::default::Default::default();
            unsafe {
                table_writer.finish(builder, |_table_writer| {});
            }
            builder.current_offset()
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRecvTypeTaskdTypeUpdated>>
        for ComRecvTypeTaskdTypeUpdated
    {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeTaskdTypeUpdated> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRecvTypeTaskdTypeUpdated>>
        for ComRecvTypeTaskdTypeUpdated
    {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRecvTypeTaskdTypeUpdated>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRecvTypeTaskdTypeUpdated> for ComRecvTypeTaskdTypeUpdated {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeTaskdTypeUpdated> {
            ComRecvTypeTaskdTypeUpdated::create(builder)
        }
    }

    /// Builder for serializing an instance of the [ComRecvTypeTaskdTypeUpdated] type.
    ///
    /// Can be created using the [ComRecvTypeTaskdTypeUpdated::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct ComRecvTypeTaskdTypeUpdatedBuilder<State>(State);

    impl ComRecvTypeTaskdTypeUpdatedBuilder<()> {
        /// Finish writing the builder to get an [Offset](::planus::Offset) to a serialized [ComRecvTypeTaskdTypeUpdated].
        #[inline]
        pub fn finish(
            self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeTaskdTypeUpdated>
        where
            Self: ::planus::WriteAsOffset<ComRecvTypeTaskdTypeUpdated>,
        {
            ::planus::WriteAsOffset::prepare(&self, builder)
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRecvTypeTaskdTypeUpdated>>
        for ComRecvTypeTaskdTypeUpdatedBuilder<()>
    {
        type Prepared = ::planus::Offset<ComRecvTypeTaskdTypeUpdated>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeTaskdTypeUpdated> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRecvTypeTaskdTypeUpdated>>
        for ComRecvTypeTaskdTypeUpdatedBuilder<()>
    {
        type Prepared = ::planus::Offset<ComRecvTypeTaskdTypeUpdated>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRecvTypeTaskdTypeUpdated>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRecvTypeTaskdTypeUpdated>
        for ComRecvTypeTaskdTypeUpdatedBuilder<()>
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeTaskdTypeUpdated> {
            ComRecvTypeTaskdTypeUpdated::create(builder)
        }
    }

    /// Reference to a deserialized [ComRecvTypeTaskdTypeUpdated].
    #[derive(Copy, Clone)]
    pub struct ComRecvTypeTaskdTypeUpdatedRef<'a>(
        #[allow(dead_code)] ::planus::table_reader::Table<'a>,
    );

    impl<'a> ComRecvTypeTaskdTypeUpdatedRef<'a> {}

    impl<'a> ::core::fmt::Debug for ComRecvTypeTaskdTypeUpdatedRef<'a> {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            let mut f = f.debug_struct("ComRecvTypeTaskdTypeUpdatedRef");

            f.finish()
        }
    }

    impl<'a> ::core::convert::TryFrom<ComRecvTypeTaskdTypeUpdatedRef<'a>>
        for ComRecvTypeTaskdTypeUpdated
    {
        type Error = ::planus::Error;

        fn try_from(_value: ComRecvTypeTaskdTypeUpdatedRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(Self {})
        }
    }

    impl<'a> ::planus::TableRead<'a> for ComRecvTypeTaskdTypeUpdatedRef<'a> {
        #[inline]
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            ::core::result::Result::Ok(Self(::planus::table_reader::Table::from_buffer(
                buffer, offset,
            )?))
        }
    }

    impl<'a> ::planus::VectorReadInner<'a> for ComRecvTypeTaskdTypeUpdatedRef<'a> {
        type Error = ::planus::Error;
        const STRIDE: usize = 4;

        unsafe fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(buffer, offset).map_err(|error_kind| {
                error_kind.with_error_location(
                    "[ComRecvTypeTaskdTypeUpdatedRef]",
                    "get",
                    buffer.offset_from_start,
                )
            })
        }
    }

    /// # Safety
    /// The planus compiler generates implementations that initialize
    /// the bytes in `write_values`.
    unsafe impl ::planus::VectorWrite<::planus::Offset<ComRecvTypeTaskdTypeUpdated>>
        for ComRecvTypeTaskdTypeUpdated
    {
        type Value = ::planus::Offset<ComRecvTypeTaskdTypeUpdated>;
        const STRIDE: usize = 4;
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> Self::Value {
            ::planus::WriteAs::prepare(self, builder)
        }

        #[inline]
        unsafe fn write_values(
            values: &[::planus::Offset<ComRecvTypeTaskdTypeUpdated>],
            bytes: *mut ::core::mem::MaybeUninit<u8>,
            buffer_position: u32,
        ) {
            let bytes = bytes as *mut [::core::mem::MaybeUninit<u8>; 4];
            for (i, v) in ::core::iter::Iterator::enumerate(values.iter()) {
                ::planus::WriteAsPrimitive::write(
                    v,
                    ::planus::Cursor::new(unsafe { &mut *bytes.add(i) }),
                    buffer_position - (Self::STRIDE * i) as u32,
                );
            }
        }
    }

    impl<'a> ::planus::ReadAsRoot<'a> for ComRecvTypeTaskdTypeUpdatedRef<'a> {
        fn read_as_root(slice: &'a [u8]) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(
                ::planus::SliceWithStartOffset {
                    buffer: slice,
                    offset_from_start: 0,
                },
                0,
            )
            .map_err(|error_kind| {
                error_kind.with_error_location(
                    "[ComRecvTypeTaskdTypeUpdatedRef]",
                    "read_as_root",
                    0,
                )
            })
        }
    }

    /// The table `ComRecvTypeTaskdTypeSame`
    ///
    /// Generated from these locations:
    /// * Table `ComRecvTypeTaskdTypeSame` in the file `fbs:57`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct ComRecvTypeTaskdTypeSame {}

    #[allow(clippy::derivable_impls)]
    impl ::core::default::Default for ComRecvTypeTaskdTypeSame {
        fn default() -> Self {
            Self {}
        }
    }

    impl ComRecvTypeTaskdTypeSame {
        /// Creates a [ComRecvTypeTaskdTypeSameBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> ComRecvTypeTaskdTypeSameBuilder<()> {
            ComRecvTypeTaskdTypeSameBuilder(())
        }

        #[allow(clippy::too_many_arguments)]
        pub fn create(builder: &mut ::planus::Builder) -> ::planus::Offset<Self> {
            let table_writer: ::planus::table_writer::TableWriter<4> =
                ::core::default::Default::default();
            unsafe {
                table_writer.finish(builder, |_table_writer| {});
            }
            builder.current_offset()
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRecvTypeTaskdTypeSame>> for ComRecvTypeTaskdTypeSame {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeTaskdTypeSame> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRecvTypeTaskdTypeSame>>
        for ComRecvTypeTaskdTypeSame
    {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRecvTypeTaskdTypeSame>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRecvTypeTaskdTypeSame> for ComRecvTypeTaskdTypeSame {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeTaskdTypeSame> {
            ComRecvTypeTaskdTypeSame::create(builder)
        }
    }

    /// Builder for serializing an instance of the [ComRecvTypeTaskdTypeSame] type.
    ///
    /// Can be created using the [ComRecvTypeTaskdTypeSame::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct ComRecvTypeTaskdTypeSameBuilder<State>(State);

    impl ComRecvTypeTaskdTypeSameBuilder<()> {
        /// Finish writing the builder to get an [Offset](::planus::Offset) to a serialized [ComRecvTypeTaskdTypeSame].
        #[inline]
        pub fn finish(
            self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeTaskdTypeSame>
        where
            Self: ::planus::WriteAsOffset<ComRecvTypeTaskdTypeSame>,
        {
            ::planus::WriteAsOffset::prepare(&self, builder)
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRecvTypeTaskdTypeSame>>
        for ComRecvTypeTaskdTypeSameBuilder<()>
    {
        type Prepared = ::planus::Offset<ComRecvTypeTaskdTypeSame>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeTaskdTypeSame> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRecvTypeTaskdTypeSame>>
        for ComRecvTypeTaskdTypeSameBuilder<()>
    {
        type Prepared = ::planus::Offset<ComRecvTypeTaskdTypeSame>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRecvTypeTaskdTypeSame>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRecvTypeTaskdTypeSame> for ComRecvTypeTaskdTypeSameBuilder<()> {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeTaskdTypeSame> {
            ComRecvTypeTaskdTypeSame::create(builder)
        }
    }

    /// Reference to a deserialized [ComRecvTypeTaskdTypeSame].
    #[derive(Copy, Clone)]
    pub struct ComRecvTypeTaskdTypeSameRef<'a>(
        #[allow(dead_code)] ::planus::table_reader::Table<'a>,
    );

    impl<'a> ComRecvTypeTaskdTypeSameRef<'a> {}

    impl<'a> ::core::fmt::Debug for ComRecvTypeTaskdTypeSameRef<'a> {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            let mut f = f.debug_struct("ComRecvTypeTaskdTypeSameRef");

            f.finish()
        }
    }

    impl<'a> ::core::convert::TryFrom<ComRecvTypeTaskdTypeSameRef<'a>> for ComRecvTypeTaskdTypeSame {
        type Error = ::planus::Error;

        fn try_from(_value: ComRecvTypeTaskdTypeSameRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(Self {})
        }
    }

    impl<'a> ::planus::TableRead<'a> for ComRecvTypeTaskdTypeSameRef<'a> {
        #[inline]
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            ::core::result::Result::Ok(Self(::planus::table_reader::Table::from_buffer(
                buffer, offset,
            )?))
        }
    }

    impl<'a> ::planus::VectorReadInner<'a> for ComRecvTypeTaskdTypeSameRef<'a> {
        type Error = ::planus::Error;
        const STRIDE: usize = 4;

        unsafe fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(buffer, offset).map_err(|error_kind| {
                error_kind.with_error_location(
                    "[ComRecvTypeTaskdTypeSameRef]",
                    "get",
                    buffer.offset_from_start,
                )
            })
        }
    }

    /// # Safety
    /// The planus compiler generates implementations that initialize
    /// the bytes in `write_values`.
    unsafe impl ::planus::VectorWrite<::planus::Offset<ComRecvTypeTaskdTypeSame>>
        for ComRecvTypeTaskdTypeSame
    {
        type Value = ::planus::Offset<ComRecvTypeTaskdTypeSame>;
        const STRIDE: usize = 4;
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> Self::Value {
            ::planus::WriteAs::prepare(self, builder)
        }

        #[inline]
        unsafe fn write_values(
            values: &[::planus::Offset<ComRecvTypeTaskdTypeSame>],
            bytes: *mut ::core::mem::MaybeUninit<u8>,
            buffer_position: u32,
        ) {
            let bytes = bytes as *mut [::core::mem::MaybeUninit<u8>; 4];
            for (i, v) in ::core::iter::Iterator::enumerate(values.iter()) {
                ::planus::WriteAsPrimitive::write(
                    v,
                    ::planus::Cursor::new(unsafe { &mut *bytes.add(i) }),
                    buffer_position - (Self::STRIDE * i) as u32,
                );
            }
        }
    }

    impl<'a> ::planus::ReadAsRoot<'a> for ComRecvTypeTaskdTypeSameRef<'a> {
        fn read_as_root(slice: &'a [u8]) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(
                ::planus::SliceWithStartOffset {
                    buffer: slice,
                    offset_from_start: 0,
                },
                0,
            )
            .map_err(|error_kind| {
                error_kind.with_error_location("[ComRecvTypeTaskdTypeSameRef]", "read_as_root", 0)
            })
        }
    }

    /// The table `ComRecvTypeTaskdTypeNone`
    ///
    /// Generated from these locations:
    /// * Table `ComRecvTypeTaskdTypeNone` in the file `fbs:58`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct ComRecvTypeTaskdTypeNone {}

    #[allow(clippy::derivable_impls)]
    impl ::core::default::Default for ComRecvTypeTaskdTypeNone {
        fn default() -> Self {
            Self {}
        }
    }

    impl ComRecvTypeTaskdTypeNone {
        /// Creates a [ComRecvTypeTaskdTypeNoneBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> ComRecvTypeTaskdTypeNoneBuilder<()> {
            ComRecvTypeTaskdTypeNoneBuilder(())
        }

        #[allow(clippy::too_many_arguments)]
        pub fn create(builder: &mut ::planus::Builder) -> ::planus::Offset<Self> {
            let table_writer: ::planus::table_writer::TableWriter<4> =
                ::core::default::Default::default();
            unsafe {
                table_writer.finish(builder, |_table_writer| {});
            }
            builder.current_offset()
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRecvTypeTaskdTypeNone>> for ComRecvTypeTaskdTypeNone {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeTaskdTypeNone> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRecvTypeTaskdTypeNone>>
        for ComRecvTypeTaskdTypeNone
    {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRecvTypeTaskdTypeNone>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRecvTypeTaskdTypeNone> for ComRecvTypeTaskdTypeNone {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeTaskdTypeNone> {
            ComRecvTypeTaskdTypeNone::create(builder)
        }
    }

    /// Builder for serializing an instance of the [ComRecvTypeTaskdTypeNone] type.
    ///
    /// Can be created using the [ComRecvTypeTaskdTypeNone::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct ComRecvTypeTaskdTypeNoneBuilder<State>(State);

    impl ComRecvTypeTaskdTypeNoneBuilder<()> {
        /// Finish writing the builder to get an [Offset](::planus::Offset) to a serialized [ComRecvTypeTaskdTypeNone].
        #[inline]
        pub fn finish(
            self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeTaskdTypeNone>
        where
            Self: ::planus::WriteAsOffset<ComRecvTypeTaskdTypeNone>,
        {
            ::planus::WriteAsOffset::prepare(&self, builder)
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRecvTypeTaskdTypeNone>>
        for ComRecvTypeTaskdTypeNoneBuilder<()>
    {
        type Prepared = ::planus::Offset<ComRecvTypeTaskdTypeNone>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeTaskdTypeNone> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRecvTypeTaskdTypeNone>>
        for ComRecvTypeTaskdTypeNoneBuilder<()>
    {
        type Prepared = ::planus::Offset<ComRecvTypeTaskdTypeNone>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRecvTypeTaskdTypeNone>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRecvTypeTaskdTypeNone> for ComRecvTypeTaskdTypeNoneBuilder<()> {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRecvTypeTaskdTypeNone> {
            ComRecvTypeTaskdTypeNone::create(builder)
        }
    }

    /// Reference to a deserialized [ComRecvTypeTaskdTypeNone].
    #[derive(Copy, Clone)]
    pub struct ComRecvTypeTaskdTypeNoneRef<'a>(
        #[allow(dead_code)] ::planus::table_reader::Table<'a>,
    );

    impl<'a> ComRecvTypeTaskdTypeNoneRef<'a> {}

    impl<'a> ::core::fmt::Debug for ComRecvTypeTaskdTypeNoneRef<'a> {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            let mut f = f.debug_struct("ComRecvTypeTaskdTypeNoneRef");

            f.finish()
        }
    }

    impl<'a> ::core::convert::TryFrom<ComRecvTypeTaskdTypeNoneRef<'a>> for ComRecvTypeTaskdTypeNone {
        type Error = ::planus::Error;

        fn try_from(_value: ComRecvTypeTaskdTypeNoneRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(Self {})
        }
    }

    impl<'a> ::planus::TableRead<'a> for ComRecvTypeTaskdTypeNoneRef<'a> {
        #[inline]
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            ::core::result::Result::Ok(Self(::planus::table_reader::Table::from_buffer(
                buffer, offset,
            )?))
        }
    }

    impl<'a> ::planus::VectorReadInner<'a> for ComRecvTypeTaskdTypeNoneRef<'a> {
        type Error = ::planus::Error;
        const STRIDE: usize = 4;

        unsafe fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(buffer, offset).map_err(|error_kind| {
                error_kind.with_error_location(
                    "[ComRecvTypeTaskdTypeNoneRef]",
                    "get",
                    buffer.offset_from_start,
                )
            })
        }
    }

    /// # Safety
    /// The planus compiler generates implementations that initialize
    /// the bytes in `write_values`.
    unsafe impl ::planus::VectorWrite<::planus::Offset<ComRecvTypeTaskdTypeNone>>
        for ComRecvTypeTaskdTypeNone
    {
        type Value = ::planus::Offset<ComRecvTypeTaskdTypeNone>;
        const STRIDE: usize = 4;
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> Self::Value {
            ::planus::WriteAs::prepare(self, builder)
        }

        #[inline]
        unsafe fn write_values(
            values: &[::planus::Offset<ComRecvTypeTaskdTypeNone>],
            bytes: *mut ::core::mem::MaybeUninit<u8>,
            buffer_position: u32,
        ) {
            let bytes = bytes as *mut [::core::mem::MaybeUninit<u8>; 4];
            for (i, v) in ::core::iter::Iterator::enumerate(values.iter()) {
                ::planus::WriteAsPrimitive::write(
                    v,
                    ::planus::Cursor::new(unsafe { &mut *bytes.add(i) }),
                    buffer_position - (Self::STRIDE * i) as u32,
                );
            }
        }
    }

    impl<'a> ::planus::ReadAsRoot<'a> for ComRecvTypeTaskdTypeNoneRef<'a> {
        fn read_as_root(slice: &'a [u8]) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(
                ::planus::SliceWithStartOffset {
                    buffer: slice,
                    offset_from_start: 0,
                },
                0,
            )
            .map_err(|error_kind| {
                error_kind.with_error_location("[ComRecvTypeTaskdTypeNoneRef]", "read_as_root", 0)
            })
        }
    }

    /// The table `ComRecvTypeFinish`
    ///
    /// Generated from these locations:
    /// * Table `ComRecvTypeFinish` in the file `fbs:59`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct ComRecvTypeFinish {}

    #[allow(clippy::derivable_impls)]
    impl ::core::default::Default for ComRecvTypeFinish {
        fn default() -> Self {
            Self {}
        }
    }

    impl ComRecvTypeFinish {
        /// Creates a [ComRecvTypeFinishBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> ComRecvTypeFinishBuilder<()> {
            ComRecvTypeFinishBuilder(())
        }

        #[allow(clippy::too_many_arguments)]
        pub fn create(builder: &mut ::planus::Builder) -> ::planus::Offset<Self> {
            let table_writer: ::planus::table_writer::TableWriter<4> =
                ::core::default::Default::default();
            unsafe {
                table_writer.finish(builder, |_table_writer| {});
            }
            builder.current_offset()
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRecvTypeFinish>> for ComRecvTypeFinish {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRecvTypeFinish> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRecvTypeFinish>> for ComRecvTypeFinish {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRecvTypeFinish>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRecvTypeFinish> for ComRecvTypeFinish {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRecvTypeFinish> {
            ComRecvTypeFinish::create(builder)
        }
    }

    /// Builder for serializing an instance of the [ComRecvTypeFinish] type.
    ///
    /// Can be created using the [ComRecvTypeFinish::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct ComRecvTypeFinishBuilder<State>(State);

    impl ComRecvTypeFinishBuilder<()> {
        /// Finish writing the builder to get an [Offset](::planus::Offset) to a serialized [ComRecvTypeFinish].
        #[inline]
        pub fn finish(self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRecvTypeFinish>
        where
            Self: ::planus::WriteAsOffset<ComRecvTypeFinish>,
        {
            ::planus::WriteAsOffset::prepare(&self, builder)
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRecvTypeFinish>> for ComRecvTypeFinishBuilder<()> {
        type Prepared = ::planus::Offset<ComRecvTypeFinish>;

        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRecvTypeFinish> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRecvTypeFinish>>
        for ComRecvTypeFinishBuilder<()>
    {
        type Prepared = ::planus::Offset<ComRecvTypeFinish>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRecvTypeFinish>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRecvTypeFinish> for ComRecvTypeFinishBuilder<()> {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRecvTypeFinish> {
            ComRecvTypeFinish::create(builder)
        }
    }

    /// Reference to a deserialized [ComRecvTypeFinish].
    #[derive(Copy, Clone)]
    pub struct ComRecvTypeFinishRef<'a>(#[allow(dead_code)] ::planus::table_reader::Table<'a>);

    impl<'a> ComRecvTypeFinishRef<'a> {}

    impl<'a> ::core::fmt::Debug for ComRecvTypeFinishRef<'a> {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            let mut f = f.debug_struct("ComRecvTypeFinishRef");

            f.finish()
        }
    }

    impl<'a> ::core::convert::TryFrom<ComRecvTypeFinishRef<'a>> for ComRecvTypeFinish {
        type Error = ::planus::Error;

        fn try_from(_value: ComRecvTypeFinishRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(Self {})
        }
    }

    impl<'a> ::planus::TableRead<'a> for ComRecvTypeFinishRef<'a> {
        #[inline]
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            ::core::result::Result::Ok(Self(::planus::table_reader::Table::from_buffer(
                buffer, offset,
            )?))
        }
    }

    impl<'a> ::planus::VectorReadInner<'a> for ComRecvTypeFinishRef<'a> {
        type Error = ::planus::Error;
        const STRIDE: usize = 4;

        unsafe fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(buffer, offset).map_err(|error_kind| {
                error_kind.with_error_location(
                    "[ComRecvTypeFinishRef]",
                    "get",
                    buffer.offset_from_start,
                )
            })
        }
    }

    /// # Safety
    /// The planus compiler generates implementations that initialize
    /// the bytes in `write_values`.
    unsafe impl ::planus::VectorWrite<::planus::Offset<ComRecvTypeFinish>> for ComRecvTypeFinish {
        type Value = ::planus::Offset<ComRecvTypeFinish>;
        const STRIDE: usize = 4;
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> Self::Value {
            ::planus::WriteAs::prepare(self, builder)
        }

        #[inline]
        unsafe fn write_values(
            values: &[::planus::Offset<ComRecvTypeFinish>],
            bytes: *mut ::core::mem::MaybeUninit<u8>,
            buffer_position: u32,
        ) {
            let bytes = bytes as *mut [::core::mem::MaybeUninit<u8>; 4];
            for (i, v) in ::core::iter::Iterator::enumerate(values.iter()) {
                ::planus::WriteAsPrimitive::write(
                    v,
                    ::planus::Cursor::new(unsafe { &mut *bytes.add(i) }),
                    buffer_position - (Self::STRIDE * i) as u32,
                );
            }
        }
    }

    impl<'a> ::planus::ReadAsRoot<'a> for ComRecvTypeFinishRef<'a> {
        fn read_as_root(slice: &'a [u8]) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(
                ::planus::SliceWithStartOffset {
                    buffer: slice,
                    offset_from_start: 0,
                },
                0,
            )
            .map_err(|error_kind| {
                error_kind.with_error_location("[ComRecvTypeFinishRef]", "read_as_root", 0)
            })
        }
    }

    /// The table `ComRespValue`
    ///
    /// Generated from these locations:
    /// * Table `ComRespValue` in the file `fbs:61`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct ComRespValue {
        /// The field `type_one` in the table `ComRespValue`
        pub type_one: ::planus::alloc::vec::Vec<self::ComRespType>,
    }

    #[allow(clippy::derivable_impls)]
    impl ::core::default::Default for ComRespValue {
        fn default() -> Self {
            Self {
                type_one: ::core::default::Default::default(),
            }
        }
    }

    impl ComRespValue {
        /// Creates a [ComRespValueBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> ComRespValueBuilder<()> {
            ComRespValueBuilder(())
        }

        #[allow(clippy::too_many_arguments)]
        pub fn create(
            builder: &mut ::planus::Builder,
            field_type_one: impl ::planus::WriteAsUnionVector<self::ComRespType>,
        ) -> ::planus::Offset<Self> {
            let prepared_type_one = field_type_one.prepare(builder);

            let mut table_writer: ::planus::table_writer::TableWriter<8> =
                ::core::default::Default::default();
            table_writer.write_entry::<::planus::Offset<[u8]>>(0);
            table_writer.write_entry::<::planus::Offset<[::planus::Offset<self::ComRespType>]>>(1);

            unsafe {
                table_writer.finish(builder, |object_writer| {
                    object_writer.write::<_, _, 4>(&prepared_type_one.tags_offset());
                    object_writer.write::<_, _, 4>(&prepared_type_one.values_offset());
                });
            }
            builder.current_offset()
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRespValue>> for ComRespValue {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRespValue> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRespValue>> for ComRespValue {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRespValue>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRespValue> for ComRespValue {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRespValue> {
            ComRespValue::create(builder, &self.type_one)
        }
    }

    /// Builder for serializing an instance of the [ComRespValue] type.
    ///
    /// Can be created using the [ComRespValue::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct ComRespValueBuilder<State>(State);

    impl ComRespValueBuilder<()> {
        /// Setter for the [`type_one` field](ComRespValue#structfield.type_one).
        #[inline]
        #[allow(clippy::type_complexity)]
        pub fn type_one<T0>(self, value: T0) -> ComRespValueBuilder<(T0,)>
        where
            T0: ::planus::WriteAsUnionVector<self::ComRespType>,
        {
            ComRespValueBuilder((value,))
        }
    }

    impl<T0> ComRespValueBuilder<(T0,)> {
        /// Finish writing the builder to get an [Offset](::planus::Offset) to a serialized [ComRespValue].
        #[inline]
        pub fn finish(self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRespValue>
        where
            Self: ::planus::WriteAsOffset<ComRespValue>,
        {
            ::planus::WriteAsOffset::prepare(&self, builder)
        }
    }

    impl<T0: ::planus::WriteAsUnionVector<self::ComRespType>>
        ::planus::WriteAs<::planus::Offset<ComRespValue>> for ComRespValueBuilder<(T0,)>
    {
        type Prepared = ::planus::Offset<ComRespValue>;

        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRespValue> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl<T0: ::planus::WriteAsUnionVector<self::ComRespType>>
        ::planus::WriteAsOptional<::planus::Offset<ComRespValue>> for ComRespValueBuilder<(T0,)>
    {
        type Prepared = ::planus::Offset<ComRespValue>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRespValue>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl<T0: ::planus::WriteAsUnionVector<self::ComRespType>> ::planus::WriteAsOffset<ComRespValue>
        for ComRespValueBuilder<(T0,)>
    {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRespValue> {
            let (v0,) = &self.0;
            ComRespValue::create(builder, v0)
        }
    }

    /// Reference to a deserialized [ComRespValue].
    #[derive(Copy, Clone)]
    pub struct ComRespValueRef<'a>(#[allow(dead_code)] ::planus::table_reader::Table<'a>);

    impl<'a> ComRespValueRef<'a> {
        /// Getter for the [`type_one` field](ComRespValue#structfield.type_one).
        #[inline]
        pub fn type_one(
            &self,
        ) -> ::planus::Result<::planus::UnionVector<'a, self::ComRespTypeRef<'a>>> {
            self.0
                .access_union_vector_required(0, "ComRespValue", "type_one")
        }
    }

    impl<'a> ::core::fmt::Debug for ComRespValueRef<'a> {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            let mut f = f.debug_struct("ComRespValueRef");
            f.field("type_one", &self.type_one());
            f.finish()
        }
    }

    impl<'a> ::core::convert::TryFrom<ComRespValueRef<'a>> for ComRespValue {
        type Error = ::planus::Error;

        #[allow(unreachable_code)]
        fn try_from(value: ComRespValueRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(Self {
                type_one: value.type_one()?.to_vec()?,
            })
        }
    }

    impl<'a> ::planus::TableRead<'a> for ComRespValueRef<'a> {
        #[inline]
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            ::core::result::Result::Ok(Self(::planus::table_reader::Table::from_buffer(
                buffer, offset,
            )?))
        }
    }

    impl<'a> ::planus::VectorReadInner<'a> for ComRespValueRef<'a> {
        type Error = ::planus::Error;
        const STRIDE: usize = 4;

        unsafe fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(buffer, offset).map_err(|error_kind| {
                error_kind.with_error_location("[ComRespValueRef]", "get", buffer.offset_from_start)
            })
        }
    }

    /// # Safety
    /// The planus compiler generates implementations that initialize
    /// the bytes in `write_values`.
    unsafe impl ::planus::VectorWrite<::planus::Offset<ComRespValue>> for ComRespValue {
        type Value = ::planus::Offset<ComRespValue>;
        const STRIDE: usize = 4;
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> Self::Value {
            ::planus::WriteAs::prepare(self, builder)
        }

        #[inline]
        unsafe fn write_values(
            values: &[::planus::Offset<ComRespValue>],
            bytes: *mut ::core::mem::MaybeUninit<u8>,
            buffer_position: u32,
        ) {
            let bytes = bytes as *mut [::core::mem::MaybeUninit<u8>; 4];
            for (i, v) in ::core::iter::Iterator::enumerate(values.iter()) {
                ::planus::WriteAsPrimitive::write(
                    v,
                    ::planus::Cursor::new(unsafe { &mut *bytes.add(i) }),
                    buffer_position - (Self::STRIDE * i) as u32,
                );
            }
        }
    }

    impl<'a> ::planus::ReadAsRoot<'a> for ComRespValueRef<'a> {
        fn read_as_root(slice: &'a [u8]) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(
                ::planus::SliceWithStartOffset {
                    buffer: slice,
                    offset_from_start: 0,
                },
                0,
            )
            .map_err(|error_kind| {
                error_kind.with_error_location("[ComRespValueRef]", "read_as_root", 0)
            })
        }
    }

    /// The union `ComRespType`
    ///
    /// Generated from these locations:
    /// * Union `ComRespType` in the file `fbs:62`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub enum ComRespType {
        /// The variant of type `ComRespTypeCb` in the union `ComRespType`
        ComRespTypeCb(::planus::alloc::boxed::Box<self::ComRespTypeCb>),

        /// The variant of type `ComRespTypeCpuRegisters` in the union `ComRespType`
        ComRespTypeCpuRegisters(::planus::alloc::boxed::Box<self::ComRespTypeCpuRegisters>),

        /// The variant of type `ComRespTypeTaskd` in the union `ComRespType`
        ComRespTypeTaskd(::planus::alloc::boxed::Box<self::ComRespTypeTaskd>),

        /// The variant of type `ComRespTypeModmapValue` in the union `ComRespType`
        ComRespTypeModmapValue(::planus::alloc::boxed::Box<self::ComRespTypeModmapValue>),

        /// The variant of type `ComRespTypeMemread` in the union `ComRespType`
        ComRespTypeMemread(::planus::alloc::boxed::Box<self::ComRespTypeMemread>),

        /// The variant of type `ComRespTypeNext` in the union `ComRespType`
        ComRespTypeNext(::planus::alloc::boxed::Box<self::ComRespTypeNext>),

        /// The variant of type `ComRespTypeBreak` in the union `ComRespType`
        ComRespTypeBreak(::planus::alloc::boxed::Box<self::ComRespTypeBreak>),
    }

    impl ComRespType {
        /// Creates a [ComRespTypeBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> ComRespTypeBuilder<::planus::Uninitialized> {
            ComRespTypeBuilder(::planus::Uninitialized)
        }

        #[inline]
        pub fn create_com_resp_type_cb(
            builder: &mut ::planus::Builder,
            value: impl ::planus::WriteAsOffset<self::ComRespTypeCb>,
        ) -> ::planus::UnionOffset<Self> {
            ::planus::UnionOffset::new(1, value.prepare(builder).downcast())
        }

        #[inline]
        pub fn create_com_resp_type_cpu_registers(
            builder: &mut ::planus::Builder,
            value: impl ::planus::WriteAsOffset<self::ComRespTypeCpuRegisters>,
        ) -> ::planus::UnionOffset<Self> {
            ::planus::UnionOffset::new(2, value.prepare(builder).downcast())
        }

        #[inline]
        pub fn create_com_resp_type_taskd(
            builder: &mut ::planus::Builder,
            value: impl ::planus::WriteAsOffset<self::ComRespTypeTaskd>,
        ) -> ::planus::UnionOffset<Self> {
            ::planus::UnionOffset::new(3, value.prepare(builder).downcast())
        }

        #[inline]
        pub fn create_com_resp_type_modmap_value(
            builder: &mut ::planus::Builder,
            value: impl ::planus::WriteAsOffset<self::ComRespTypeModmapValue>,
        ) -> ::planus::UnionOffset<Self> {
            ::planus::UnionOffset::new(4, value.prepare(builder).downcast())
        }

        #[inline]
        pub fn create_com_resp_type_memread(
            builder: &mut ::planus::Builder,
            value: impl ::planus::WriteAsOffset<self::ComRespTypeMemread>,
        ) -> ::planus::UnionOffset<Self> {
            ::planus::UnionOffset::new(5, value.prepare(builder).downcast())
        }

        #[inline]
        pub fn create_com_resp_type_next(
            builder: &mut ::planus::Builder,
            value: impl ::planus::WriteAsOffset<self::ComRespTypeNext>,
        ) -> ::planus::UnionOffset<Self> {
            ::planus::UnionOffset::new(6, value.prepare(builder).downcast())
        }

        #[inline]
        pub fn create_com_resp_type_break(
            builder: &mut ::planus::Builder,
            value: impl ::planus::WriteAsOffset<self::ComRespTypeBreak>,
        ) -> ::planus::UnionOffset<Self> {
            ::planus::UnionOffset::new(7, value.prepare(builder).downcast())
        }
    }

    impl ::planus::WriteAsUnion<ComRespType> for ComRespType {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::UnionOffset<Self> {
            match self {
                Self::ComRespTypeCb(value) => Self::create_com_resp_type_cb(builder, value),
                Self::ComRespTypeCpuRegisters(value) => {
                    Self::create_com_resp_type_cpu_registers(builder, value)
                }
                Self::ComRespTypeTaskd(value) => Self::create_com_resp_type_taskd(builder, value),
                Self::ComRespTypeModmapValue(value) => {
                    Self::create_com_resp_type_modmap_value(builder, value)
                }
                Self::ComRespTypeMemread(value) => {
                    Self::create_com_resp_type_memread(builder, value)
                }
                Self::ComRespTypeNext(value) => Self::create_com_resp_type_next(builder, value),
                Self::ComRespTypeBreak(value) => Self::create_com_resp_type_break(builder, value),
            }
        }
    }

    impl ::planus::WriteAsOptionalUnion<ComRespType> for ComRespType {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::UnionOffset<Self>> {
            ::core::option::Option::Some(::planus::WriteAsUnion::prepare(self, builder))
        }
    }

    /// Builder for serializing an instance of the [ComRespType] type.
    ///
    /// Can be created using the [ComRespType::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct ComRespTypeBuilder<T>(T);

    impl ComRespTypeBuilder<::planus::Uninitialized> {
        /// Creates an instance of the [`ComRespTypeCb` variant](ComRespType#variant.ComRespTypeCb).
        #[inline]
        pub fn com_resp_type_cb<T>(
            self,
            value: T,
        ) -> ComRespTypeBuilder<::planus::Initialized<1, T>>
        where
            T: ::planus::WriteAsOffset<self::ComRespTypeCb>,
        {
            ComRespTypeBuilder(::planus::Initialized(value))
        }

        /// Creates an instance of the [`ComRespTypeCpuRegisters` variant](ComRespType#variant.ComRespTypeCpuRegisters).
        #[inline]
        pub fn com_resp_type_cpu_registers<T>(
            self,
            value: T,
        ) -> ComRespTypeBuilder<::planus::Initialized<2, T>>
        where
            T: ::planus::WriteAsOffset<self::ComRespTypeCpuRegisters>,
        {
            ComRespTypeBuilder(::planus::Initialized(value))
        }

        /// Creates an instance of the [`ComRespTypeTaskd` variant](ComRespType#variant.ComRespTypeTaskd).
        #[inline]
        pub fn com_resp_type_taskd<T>(
            self,
            value: T,
        ) -> ComRespTypeBuilder<::planus::Initialized<3, T>>
        where
            T: ::planus::WriteAsOffset<self::ComRespTypeTaskd>,
        {
            ComRespTypeBuilder(::planus::Initialized(value))
        }

        /// Creates an instance of the [`ComRespTypeModmapValue` variant](ComRespType#variant.ComRespTypeModmapValue).
        #[inline]
        pub fn com_resp_type_modmap_value<T>(
            self,
            value: T,
        ) -> ComRespTypeBuilder<::planus::Initialized<4, T>>
        where
            T: ::planus::WriteAsOffset<self::ComRespTypeModmapValue>,
        {
            ComRespTypeBuilder(::planus::Initialized(value))
        }

        /// Creates an instance of the [`ComRespTypeMemread` variant](ComRespType#variant.ComRespTypeMemread).
        #[inline]
        pub fn com_resp_type_memread<T>(
            self,
            value: T,
        ) -> ComRespTypeBuilder<::planus::Initialized<5, T>>
        where
            T: ::planus::WriteAsOffset<self::ComRespTypeMemread>,
        {
            ComRespTypeBuilder(::planus::Initialized(value))
        }

        /// Creates an instance of the [`ComRespTypeNext` variant](ComRespType#variant.ComRespTypeNext).
        #[inline]
        pub fn com_resp_type_next<T>(
            self,
            value: T,
        ) -> ComRespTypeBuilder<::planus::Initialized<6, T>>
        where
            T: ::planus::WriteAsOffset<self::ComRespTypeNext>,
        {
            ComRespTypeBuilder(::planus::Initialized(value))
        }

        /// Creates an instance of the [`ComRespTypeBreak` variant](ComRespType#variant.ComRespTypeBreak).
        #[inline]
        pub fn com_resp_type_break<T>(
            self,
            value: T,
        ) -> ComRespTypeBuilder<::planus::Initialized<7, T>>
        where
            T: ::planus::WriteAsOffset<self::ComRespTypeBreak>,
        {
            ComRespTypeBuilder(::planus::Initialized(value))
        }
    }

    impl<const N: u8, T> ComRespTypeBuilder<::planus::Initialized<N, T>> {
        /// Finish writing the builder to get an [UnionOffset](::planus::UnionOffset) to a serialized [ComRespType].
        #[inline]
        pub fn finish(self, builder: &mut ::planus::Builder) -> ::planus::UnionOffset<ComRespType>
        where
            Self: ::planus::WriteAsUnion<ComRespType>,
        {
            ::planus::WriteAsUnion::prepare(&self, builder)
        }
    }

    impl<T> ::planus::WriteAsUnion<ComRespType> for ComRespTypeBuilder<::planus::Initialized<1, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRespTypeCb>,
    {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::UnionOffset<ComRespType> {
            ::planus::UnionOffset::new(1, (self.0).0.prepare(builder).downcast())
        }
    }

    impl<T> ::planus::WriteAsOptionalUnion<ComRespType>
        for ComRespTypeBuilder<::planus::Initialized<1, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRespTypeCb>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::UnionOffset<ComRespType>> {
            ::core::option::Option::Some(::planus::WriteAsUnion::prepare(self, builder))
        }
    }
    impl<T> ::planus::WriteAsUnion<ComRespType> for ComRespTypeBuilder<::planus::Initialized<2, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRespTypeCpuRegisters>,
    {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::UnionOffset<ComRespType> {
            ::planus::UnionOffset::new(2, (self.0).0.prepare(builder).downcast())
        }
    }

    impl<T> ::planus::WriteAsOptionalUnion<ComRespType>
        for ComRespTypeBuilder<::planus::Initialized<2, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRespTypeCpuRegisters>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::UnionOffset<ComRespType>> {
            ::core::option::Option::Some(::planus::WriteAsUnion::prepare(self, builder))
        }
    }
    impl<T> ::planus::WriteAsUnion<ComRespType> for ComRespTypeBuilder<::planus::Initialized<3, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRespTypeTaskd>,
    {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::UnionOffset<ComRespType> {
            ::planus::UnionOffset::new(3, (self.0).0.prepare(builder).downcast())
        }
    }

    impl<T> ::planus::WriteAsOptionalUnion<ComRespType>
        for ComRespTypeBuilder<::planus::Initialized<3, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRespTypeTaskd>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::UnionOffset<ComRespType>> {
            ::core::option::Option::Some(::planus::WriteAsUnion::prepare(self, builder))
        }
    }
    impl<T> ::planus::WriteAsUnion<ComRespType> for ComRespTypeBuilder<::planus::Initialized<4, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRespTypeModmapValue>,
    {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::UnionOffset<ComRespType> {
            ::planus::UnionOffset::new(4, (self.0).0.prepare(builder).downcast())
        }
    }

    impl<T> ::planus::WriteAsOptionalUnion<ComRespType>
        for ComRespTypeBuilder<::planus::Initialized<4, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRespTypeModmapValue>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::UnionOffset<ComRespType>> {
            ::core::option::Option::Some(::planus::WriteAsUnion::prepare(self, builder))
        }
    }
    impl<T> ::planus::WriteAsUnion<ComRespType> for ComRespTypeBuilder<::planus::Initialized<5, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRespTypeMemread>,
    {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::UnionOffset<ComRespType> {
            ::planus::UnionOffset::new(5, (self.0).0.prepare(builder).downcast())
        }
    }

    impl<T> ::planus::WriteAsOptionalUnion<ComRespType>
        for ComRespTypeBuilder<::planus::Initialized<5, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRespTypeMemread>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::UnionOffset<ComRespType>> {
            ::core::option::Option::Some(::planus::WriteAsUnion::prepare(self, builder))
        }
    }
    impl<T> ::planus::WriteAsUnion<ComRespType> for ComRespTypeBuilder<::planus::Initialized<6, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRespTypeNext>,
    {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::UnionOffset<ComRespType> {
            ::planus::UnionOffset::new(6, (self.0).0.prepare(builder).downcast())
        }
    }

    impl<T> ::planus::WriteAsOptionalUnion<ComRespType>
        for ComRespTypeBuilder<::planus::Initialized<6, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRespTypeNext>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::UnionOffset<ComRespType>> {
            ::core::option::Option::Some(::planus::WriteAsUnion::prepare(self, builder))
        }
    }
    impl<T> ::planus::WriteAsUnion<ComRespType> for ComRespTypeBuilder<::planus::Initialized<7, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRespTypeBreak>,
    {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::UnionOffset<ComRespType> {
            ::planus::UnionOffset::new(7, (self.0).0.prepare(builder).downcast())
        }
    }

    impl<T> ::planus::WriteAsOptionalUnion<ComRespType>
        for ComRespTypeBuilder<::planus::Initialized<7, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRespTypeBreak>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::UnionOffset<ComRespType>> {
            ::core::option::Option::Some(::planus::WriteAsUnion::prepare(self, builder))
        }
    }

    /// Reference to a deserialized [ComRespType].
    #[derive(Copy, Clone, Debug)]
    pub enum ComRespTypeRef<'a> {
        ComRespTypeCb(self::ComRespTypeCbRef<'a>),
        ComRespTypeCpuRegisters(self::ComRespTypeCpuRegistersRef<'a>),
        ComRespTypeTaskd(self::ComRespTypeTaskdRef<'a>),
        ComRespTypeModmapValue(self::ComRespTypeModmapValueRef<'a>),
        ComRespTypeMemread(self::ComRespTypeMemreadRef<'a>),
        ComRespTypeNext(self::ComRespTypeNextRef<'a>),
        ComRespTypeBreak(self::ComRespTypeBreakRef<'a>),
    }

    impl<'a> ::core::convert::TryFrom<ComRespTypeRef<'a>> for ComRespType {
        type Error = ::planus::Error;

        fn try_from(value: ComRespTypeRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(match value {
                ComRespTypeRef::ComRespTypeCb(value) => Self::ComRespTypeCb(
                    ::planus::alloc::boxed::Box::new(::core::convert::TryFrom::try_from(value)?),
                ),

                ComRespTypeRef::ComRespTypeCpuRegisters(value) => Self::ComRespTypeCpuRegisters(
                    ::planus::alloc::boxed::Box::new(::core::convert::TryFrom::try_from(value)?),
                ),

                ComRespTypeRef::ComRespTypeTaskd(value) => Self::ComRespTypeTaskd(
                    ::planus::alloc::boxed::Box::new(::core::convert::TryFrom::try_from(value)?),
                ),

                ComRespTypeRef::ComRespTypeModmapValue(value) => Self::ComRespTypeModmapValue(
                    ::planus::alloc::boxed::Box::new(::core::convert::TryFrom::try_from(value)?),
                ),

                ComRespTypeRef::ComRespTypeMemread(value) => Self::ComRespTypeMemread(
                    ::planus::alloc::boxed::Box::new(::core::convert::TryFrom::try_from(value)?),
                ),

                ComRespTypeRef::ComRespTypeNext(value) => Self::ComRespTypeNext(
                    ::planus::alloc::boxed::Box::new(::core::convert::TryFrom::try_from(value)?),
                ),

                ComRespTypeRef::ComRespTypeBreak(value) => Self::ComRespTypeBreak(
                    ::planus::alloc::boxed::Box::new(::core::convert::TryFrom::try_from(value)?),
                ),
            })
        }
    }

    impl<'a> ::planus::TableReadUnion<'a> for ComRespTypeRef<'a> {
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            tag: u8,
            field_offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            match tag {
                1 => ::core::result::Result::Ok(Self::ComRespTypeCb(
                    ::planus::TableRead::from_buffer(buffer, field_offset)?,
                )),
                2 => ::core::result::Result::Ok(Self::ComRespTypeCpuRegisters(
                    ::planus::TableRead::from_buffer(buffer, field_offset)?,
                )),
                3 => ::core::result::Result::Ok(Self::ComRespTypeTaskd(
                    ::planus::TableRead::from_buffer(buffer, field_offset)?,
                )),
                4 => ::core::result::Result::Ok(Self::ComRespTypeModmapValue(
                    ::planus::TableRead::from_buffer(buffer, field_offset)?,
                )),
                5 => ::core::result::Result::Ok(Self::ComRespTypeMemread(
                    ::planus::TableRead::from_buffer(buffer, field_offset)?,
                )),
                6 => ::core::result::Result::Ok(Self::ComRespTypeNext(
                    ::planus::TableRead::from_buffer(buffer, field_offset)?,
                )),
                7 => ::core::result::Result::Ok(Self::ComRespTypeBreak(
                    ::planus::TableRead::from_buffer(buffer, field_offset)?,
                )),
                _ => ::core::result::Result::Err(::planus::errors::ErrorKind::UnknownUnionTag {
                    tag,
                }),
            }
        }
    }

    impl<'a> ::planus::VectorReadUnion<'a> for ComRespTypeRef<'a> {
        const VECTOR_NAME: &'static str = "[ComRespTypeRef]";
    }

    /// The table `ComRespTypeCb`
    ///
    /// Generated from these locations:
    /// * Table `ComRespTypeCb` in the file `fbs:67`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct ComRespTypeCb {
        /// The field `exec_block_one` in the table `ComRespTypeCb`
        pub exec_block_one: ::planus::alloc::vec::Vec<bool>,
        /// The field `exec_insn_one` in the table `ComRespTypeCb`
        pub exec_insn_one: ::planus::alloc::vec::Vec<bool>,
        /// The field `memread_virt_one` in the table `ComRespTypeCb`
        pub memread_virt_one: ::planus::alloc::vec::Vec<bool>,
        /// The field `memread_phys_one` in the table `ComRespTypeCb`
        pub memread_phys_one: ::planus::alloc::vec::Vec<bool>,
    }

    #[allow(clippy::derivable_impls)]
    impl ::core::default::Default for ComRespTypeCb {
        fn default() -> Self {
            Self {
                exec_block_one: ::core::default::Default::default(),
                exec_insn_one: ::core::default::Default::default(),
                memread_virt_one: ::core::default::Default::default(),
                memread_phys_one: ::core::default::Default::default(),
            }
        }
    }

    impl ComRespTypeCb {
        /// Creates a [ComRespTypeCbBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> ComRespTypeCbBuilder<()> {
            ComRespTypeCbBuilder(())
        }

        #[allow(clippy::too_many_arguments)]
        pub fn create(
            builder: &mut ::planus::Builder,
            field_exec_block_one: impl ::planus::WriteAs<::planus::Offset<[bool]>>,
            field_exec_insn_one: impl ::planus::WriteAs<::planus::Offset<[bool]>>,
            field_memread_virt_one: impl ::planus::WriteAs<::planus::Offset<[bool]>>,
            field_memread_phys_one: impl ::planus::WriteAs<::planus::Offset<[bool]>>,
        ) -> ::planus::Offset<Self> {
            let prepared_exec_block_one = field_exec_block_one.prepare(builder);
            let prepared_exec_insn_one = field_exec_insn_one.prepare(builder);
            let prepared_memread_virt_one = field_memread_virt_one.prepare(builder);
            let prepared_memread_phys_one = field_memread_phys_one.prepare(builder);

            let mut table_writer: ::planus::table_writer::TableWriter<12> =
                ::core::default::Default::default();
            table_writer.write_entry::<::planus::Offset<[bool]>>(0);
            table_writer.write_entry::<::planus::Offset<[bool]>>(1);
            table_writer.write_entry::<::planus::Offset<[bool]>>(2);
            table_writer.write_entry::<::planus::Offset<[bool]>>(3);

            unsafe {
                table_writer.finish(builder, |object_writer| {
                    object_writer.write::<_, _, 4>(&prepared_exec_block_one);
                    object_writer.write::<_, _, 4>(&prepared_exec_insn_one);
                    object_writer.write::<_, _, 4>(&prepared_memread_virt_one);
                    object_writer.write::<_, _, 4>(&prepared_memread_phys_one);
                });
            }
            builder.current_offset()
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRespTypeCb>> for ComRespTypeCb {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRespTypeCb> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRespTypeCb>> for ComRespTypeCb {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRespTypeCb>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRespTypeCb> for ComRespTypeCb {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRespTypeCb> {
            ComRespTypeCb::create(
                builder,
                &self.exec_block_one,
                &self.exec_insn_one,
                &self.memread_virt_one,
                &self.memread_phys_one,
            )
        }
    }

    /// Builder for serializing an instance of the [ComRespTypeCb] type.
    ///
    /// Can be created using the [ComRespTypeCb::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct ComRespTypeCbBuilder<State>(State);

    impl ComRespTypeCbBuilder<()> {
        /// Setter for the [`exec_block_one` field](ComRespTypeCb#structfield.exec_block_one).
        #[inline]
        #[allow(clippy::type_complexity)]
        pub fn exec_block_one<T0>(self, value: T0) -> ComRespTypeCbBuilder<(T0,)>
        where
            T0: ::planus::WriteAs<::planus::Offset<[bool]>>,
        {
            ComRespTypeCbBuilder((value,))
        }
    }

    impl<T0> ComRespTypeCbBuilder<(T0,)> {
        /// Setter for the [`exec_insn_one` field](ComRespTypeCb#structfield.exec_insn_one).
        #[inline]
        #[allow(clippy::type_complexity)]
        pub fn exec_insn_one<T1>(self, value: T1) -> ComRespTypeCbBuilder<(T0, T1)>
        where
            T1: ::planus::WriteAs<::planus::Offset<[bool]>>,
        {
            let (v0,) = self.0;
            ComRespTypeCbBuilder((v0, value))
        }
    }

    impl<T0, T1> ComRespTypeCbBuilder<(T0, T1)> {
        /// Setter for the [`memread_virt_one` field](ComRespTypeCb#structfield.memread_virt_one).
        #[inline]
        #[allow(clippy::type_complexity)]
        pub fn memread_virt_one<T2>(self, value: T2) -> ComRespTypeCbBuilder<(T0, T1, T2)>
        where
            T2: ::planus::WriteAs<::planus::Offset<[bool]>>,
        {
            let (v0, v1) = self.0;
            ComRespTypeCbBuilder((v0, v1, value))
        }
    }

    impl<T0, T1, T2> ComRespTypeCbBuilder<(T0, T1, T2)> {
        /// Setter for the [`memread_phys_one` field](ComRespTypeCb#structfield.memread_phys_one).
        #[inline]
        #[allow(clippy::type_complexity)]
        pub fn memread_phys_one<T3>(self, value: T3) -> ComRespTypeCbBuilder<(T0, T1, T2, T3)>
        where
            T3: ::planus::WriteAs<::planus::Offset<[bool]>>,
        {
            let (v0, v1, v2) = self.0;
            ComRespTypeCbBuilder((v0, v1, v2, value))
        }
    }

    impl<T0, T1, T2, T3> ComRespTypeCbBuilder<(T0, T1, T2, T3)> {
        /// Finish writing the builder to get an [Offset](::planus::Offset) to a serialized [ComRespTypeCb].
        #[inline]
        pub fn finish(self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRespTypeCb>
        where
            Self: ::planus::WriteAsOffset<ComRespTypeCb>,
        {
            ::planus::WriteAsOffset::prepare(&self, builder)
        }
    }

    impl<
            T0: ::planus::WriteAs<::planus::Offset<[bool]>>,
            T1: ::planus::WriteAs<::planus::Offset<[bool]>>,
            T2: ::planus::WriteAs<::planus::Offset<[bool]>>,
            T3: ::planus::WriteAs<::planus::Offset<[bool]>>,
        > ::planus::WriteAs<::planus::Offset<ComRespTypeCb>>
        for ComRespTypeCbBuilder<(T0, T1, T2, T3)>
    {
        type Prepared = ::planus::Offset<ComRespTypeCb>;

        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRespTypeCb> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl<
            T0: ::planus::WriteAs<::planus::Offset<[bool]>>,
            T1: ::planus::WriteAs<::planus::Offset<[bool]>>,
            T2: ::planus::WriteAs<::planus::Offset<[bool]>>,
            T3: ::planus::WriteAs<::planus::Offset<[bool]>>,
        > ::planus::WriteAsOptional<::planus::Offset<ComRespTypeCb>>
        for ComRespTypeCbBuilder<(T0, T1, T2, T3)>
    {
        type Prepared = ::planus::Offset<ComRespTypeCb>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRespTypeCb>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl<
            T0: ::planus::WriteAs<::planus::Offset<[bool]>>,
            T1: ::planus::WriteAs<::planus::Offset<[bool]>>,
            T2: ::planus::WriteAs<::planus::Offset<[bool]>>,
            T3: ::planus::WriteAs<::planus::Offset<[bool]>>,
        > ::planus::WriteAsOffset<ComRespTypeCb> for ComRespTypeCbBuilder<(T0, T1, T2, T3)>
    {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRespTypeCb> {
            let (v0, v1, v2, v3) = &self.0;
            ComRespTypeCb::create(builder, v0, v1, v2, v3)
        }
    }

    /// Reference to a deserialized [ComRespTypeCb].
    #[derive(Copy, Clone)]
    pub struct ComRespTypeCbRef<'a>(#[allow(dead_code)] ::planus::table_reader::Table<'a>);

    impl<'a> ComRespTypeCbRef<'a> {
        /// Getter for the [`exec_block_one` field](ComRespTypeCb#structfield.exec_block_one).
        #[inline]
        pub fn exec_block_one(&self) -> ::planus::Result<::planus::Vector<'a, bool>> {
            self.0.access_required(0, "ComRespTypeCb", "exec_block_one")
        }

        /// Getter for the [`exec_insn_one` field](ComRespTypeCb#structfield.exec_insn_one).
        #[inline]
        pub fn exec_insn_one(&self) -> ::planus::Result<::planus::Vector<'a, bool>> {
            self.0.access_required(1, "ComRespTypeCb", "exec_insn_one")
        }

        /// Getter for the [`memread_virt_one` field](ComRespTypeCb#structfield.memread_virt_one).
        #[inline]
        pub fn memread_virt_one(&self) -> ::planus::Result<::planus::Vector<'a, bool>> {
            self.0
                .access_required(2, "ComRespTypeCb", "memread_virt_one")
        }

        /// Getter for the [`memread_phys_one` field](ComRespTypeCb#structfield.memread_phys_one).
        #[inline]
        pub fn memread_phys_one(&self) -> ::planus::Result<::planus::Vector<'a, bool>> {
            self.0
                .access_required(3, "ComRespTypeCb", "memread_phys_one")
        }
    }

    impl<'a> ::core::fmt::Debug for ComRespTypeCbRef<'a> {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            let mut f = f.debug_struct("ComRespTypeCbRef");
            f.field("exec_block_one", &self.exec_block_one());
            f.field("exec_insn_one", &self.exec_insn_one());
            f.field("memread_virt_one", &self.memread_virt_one());
            f.field("memread_phys_one", &self.memread_phys_one());
            f.finish()
        }
    }

    impl<'a> ::core::convert::TryFrom<ComRespTypeCbRef<'a>> for ComRespTypeCb {
        type Error = ::planus::Error;

        #[allow(unreachable_code)]
        fn try_from(value: ComRespTypeCbRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(Self {
                exec_block_one: value.exec_block_one()?.to_vec()?,
                exec_insn_one: value.exec_insn_one()?.to_vec()?,
                memread_virt_one: value.memread_virt_one()?.to_vec()?,
                memread_phys_one: value.memread_phys_one()?.to_vec()?,
            })
        }
    }

    impl<'a> ::planus::TableRead<'a> for ComRespTypeCbRef<'a> {
        #[inline]
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            ::core::result::Result::Ok(Self(::planus::table_reader::Table::from_buffer(
                buffer, offset,
            )?))
        }
    }

    impl<'a> ::planus::VectorReadInner<'a> for ComRespTypeCbRef<'a> {
        type Error = ::planus::Error;
        const STRIDE: usize = 4;

        unsafe fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(buffer, offset).map_err(|error_kind| {
                error_kind.with_error_location(
                    "[ComRespTypeCbRef]",
                    "get",
                    buffer.offset_from_start,
                )
            })
        }
    }

    /// # Safety
    /// The planus compiler generates implementations that initialize
    /// the bytes in `write_values`.
    unsafe impl ::planus::VectorWrite<::planus::Offset<ComRespTypeCb>> for ComRespTypeCb {
        type Value = ::planus::Offset<ComRespTypeCb>;
        const STRIDE: usize = 4;
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> Self::Value {
            ::planus::WriteAs::prepare(self, builder)
        }

        #[inline]
        unsafe fn write_values(
            values: &[::planus::Offset<ComRespTypeCb>],
            bytes: *mut ::core::mem::MaybeUninit<u8>,
            buffer_position: u32,
        ) {
            let bytes = bytes as *mut [::core::mem::MaybeUninit<u8>; 4];
            for (i, v) in ::core::iter::Iterator::enumerate(values.iter()) {
                ::planus::WriteAsPrimitive::write(
                    v,
                    ::planus::Cursor::new(unsafe { &mut *bytes.add(i) }),
                    buffer_position - (Self::STRIDE * i) as u32,
                );
            }
        }
    }

    impl<'a> ::planus::ReadAsRoot<'a> for ComRespTypeCbRef<'a> {
        fn read_as_root(slice: &'a [u8]) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(
                ::planus::SliceWithStartOffset {
                    buffer: slice,
                    offset_from_start: 0,
                },
                0,
            )
            .map_err(|error_kind| {
                error_kind.with_error_location("[ComRespTypeCbRef]", "read_as_root", 0)
            })
        }
    }

    /// The table `ComRespTypeCpuRegisters`
    ///
    /// Generated from these locations:
    /// * Table `ComRespTypeCpuRegisters` in the file `fbs:73`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct ComRespTypeCpuRegisters {}

    #[allow(clippy::derivable_impls)]
    impl ::core::default::Default for ComRespTypeCpuRegisters {
        fn default() -> Self {
            Self {}
        }
    }

    impl ComRespTypeCpuRegisters {
        /// Creates a [ComRespTypeCpuRegistersBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> ComRespTypeCpuRegistersBuilder<()> {
            ComRespTypeCpuRegistersBuilder(())
        }

        #[allow(clippy::too_many_arguments)]
        pub fn create(builder: &mut ::planus::Builder) -> ::planus::Offset<Self> {
            let table_writer: ::planus::table_writer::TableWriter<4> =
                ::core::default::Default::default();
            unsafe {
                table_writer.finish(builder, |_table_writer| {});
            }
            builder.current_offset()
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRespTypeCpuRegisters>> for ComRespTypeCpuRegisters {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRespTypeCpuRegisters> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRespTypeCpuRegisters>>
        for ComRespTypeCpuRegisters
    {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRespTypeCpuRegisters>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRespTypeCpuRegisters> for ComRespTypeCpuRegisters {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRespTypeCpuRegisters> {
            ComRespTypeCpuRegisters::create(builder)
        }
    }

    /// Builder for serializing an instance of the [ComRespTypeCpuRegisters] type.
    ///
    /// Can be created using the [ComRespTypeCpuRegisters::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct ComRespTypeCpuRegistersBuilder<State>(State);

    impl ComRespTypeCpuRegistersBuilder<()> {
        /// Finish writing the builder to get an [Offset](::planus::Offset) to a serialized [ComRespTypeCpuRegisters].
        #[inline]
        pub fn finish(
            self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRespTypeCpuRegisters>
        where
            Self: ::planus::WriteAsOffset<ComRespTypeCpuRegisters>,
        {
            ::planus::WriteAsOffset::prepare(&self, builder)
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRespTypeCpuRegisters>>
        for ComRespTypeCpuRegistersBuilder<()>
    {
        type Prepared = ::planus::Offset<ComRespTypeCpuRegisters>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRespTypeCpuRegisters> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRespTypeCpuRegisters>>
        for ComRespTypeCpuRegistersBuilder<()>
    {
        type Prepared = ::planus::Offset<ComRespTypeCpuRegisters>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRespTypeCpuRegisters>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRespTypeCpuRegisters> for ComRespTypeCpuRegistersBuilder<()> {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRespTypeCpuRegisters> {
            ComRespTypeCpuRegisters::create(builder)
        }
    }

    /// Reference to a deserialized [ComRespTypeCpuRegisters].
    #[derive(Copy, Clone)]
    pub struct ComRespTypeCpuRegistersRef<'a>(
        #[allow(dead_code)] ::planus::table_reader::Table<'a>,
    );

    impl<'a> ComRespTypeCpuRegistersRef<'a> {}

    impl<'a> ::core::fmt::Debug for ComRespTypeCpuRegistersRef<'a> {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            let mut f = f.debug_struct("ComRespTypeCpuRegistersRef");

            f.finish()
        }
    }

    impl<'a> ::core::convert::TryFrom<ComRespTypeCpuRegistersRef<'a>> for ComRespTypeCpuRegisters {
        type Error = ::planus::Error;

        fn try_from(_value: ComRespTypeCpuRegistersRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(Self {})
        }
    }

    impl<'a> ::planus::TableRead<'a> for ComRespTypeCpuRegistersRef<'a> {
        #[inline]
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            ::core::result::Result::Ok(Self(::planus::table_reader::Table::from_buffer(
                buffer, offset,
            )?))
        }
    }

    impl<'a> ::planus::VectorReadInner<'a> for ComRespTypeCpuRegistersRef<'a> {
        type Error = ::planus::Error;
        const STRIDE: usize = 4;

        unsafe fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(buffer, offset).map_err(|error_kind| {
                error_kind.with_error_location(
                    "[ComRespTypeCpuRegistersRef]",
                    "get",
                    buffer.offset_from_start,
                )
            })
        }
    }

    /// # Safety
    /// The planus compiler generates implementations that initialize
    /// the bytes in `write_values`.
    unsafe impl ::planus::VectorWrite<::planus::Offset<ComRespTypeCpuRegisters>>
        for ComRespTypeCpuRegisters
    {
        type Value = ::planus::Offset<ComRespTypeCpuRegisters>;
        const STRIDE: usize = 4;
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> Self::Value {
            ::planus::WriteAs::prepare(self, builder)
        }

        #[inline]
        unsafe fn write_values(
            values: &[::planus::Offset<ComRespTypeCpuRegisters>],
            bytes: *mut ::core::mem::MaybeUninit<u8>,
            buffer_position: u32,
        ) {
            let bytes = bytes as *mut [::core::mem::MaybeUninit<u8>; 4];
            for (i, v) in ::core::iter::Iterator::enumerate(values.iter()) {
                ::planus::WriteAsPrimitive::write(
                    v,
                    ::planus::Cursor::new(unsafe { &mut *bytes.add(i) }),
                    buffer_position - (Self::STRIDE * i) as u32,
                );
            }
        }
    }

    impl<'a> ::planus::ReadAsRoot<'a> for ComRespTypeCpuRegistersRef<'a> {
        fn read_as_root(slice: &'a [u8]) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(
                ::planus::SliceWithStartOffset {
                    buffer: slice,
                    offset_from_start: 0,
                },
                0,
            )
            .map_err(|error_kind| {
                error_kind.with_error_location("[ComRespTypeCpuRegistersRef]", "read_as_root", 0)
            })
        }
    }

    /// The table `ComRespTypeTaskd`
    ///
    /// Generated from these locations:
    /// * Table `ComRespTypeTaskd` in the file `fbs:74`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct ComRespTypeTaskd {}

    #[allow(clippy::derivable_impls)]
    impl ::core::default::Default for ComRespTypeTaskd {
        fn default() -> Self {
            Self {}
        }
    }

    impl ComRespTypeTaskd {
        /// Creates a [ComRespTypeTaskdBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> ComRespTypeTaskdBuilder<()> {
            ComRespTypeTaskdBuilder(())
        }

        #[allow(clippy::too_many_arguments)]
        pub fn create(builder: &mut ::planus::Builder) -> ::planus::Offset<Self> {
            let table_writer: ::planus::table_writer::TableWriter<4> =
                ::core::default::Default::default();
            unsafe {
                table_writer.finish(builder, |_table_writer| {});
            }
            builder.current_offset()
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRespTypeTaskd>> for ComRespTypeTaskd {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRespTypeTaskd> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRespTypeTaskd>> for ComRespTypeTaskd {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRespTypeTaskd>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRespTypeTaskd> for ComRespTypeTaskd {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRespTypeTaskd> {
            ComRespTypeTaskd::create(builder)
        }
    }

    /// Builder for serializing an instance of the [ComRespTypeTaskd] type.
    ///
    /// Can be created using the [ComRespTypeTaskd::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct ComRespTypeTaskdBuilder<State>(State);

    impl ComRespTypeTaskdBuilder<()> {
        /// Finish writing the builder to get an [Offset](::planus::Offset) to a serialized [ComRespTypeTaskd].
        #[inline]
        pub fn finish(self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRespTypeTaskd>
        where
            Self: ::planus::WriteAsOffset<ComRespTypeTaskd>,
        {
            ::planus::WriteAsOffset::prepare(&self, builder)
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRespTypeTaskd>> for ComRespTypeTaskdBuilder<()> {
        type Prepared = ::planus::Offset<ComRespTypeTaskd>;

        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRespTypeTaskd> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRespTypeTaskd>> for ComRespTypeTaskdBuilder<()> {
        type Prepared = ::planus::Offset<ComRespTypeTaskd>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRespTypeTaskd>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRespTypeTaskd> for ComRespTypeTaskdBuilder<()> {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRespTypeTaskd> {
            ComRespTypeTaskd::create(builder)
        }
    }

    /// Reference to a deserialized [ComRespTypeTaskd].
    #[derive(Copy, Clone)]
    pub struct ComRespTypeTaskdRef<'a>(#[allow(dead_code)] ::planus::table_reader::Table<'a>);

    impl<'a> ComRespTypeTaskdRef<'a> {}

    impl<'a> ::core::fmt::Debug for ComRespTypeTaskdRef<'a> {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            let mut f = f.debug_struct("ComRespTypeTaskdRef");

            f.finish()
        }
    }

    impl<'a> ::core::convert::TryFrom<ComRespTypeTaskdRef<'a>> for ComRespTypeTaskd {
        type Error = ::planus::Error;

        fn try_from(_value: ComRespTypeTaskdRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(Self {})
        }
    }

    impl<'a> ::planus::TableRead<'a> for ComRespTypeTaskdRef<'a> {
        #[inline]
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            ::core::result::Result::Ok(Self(::planus::table_reader::Table::from_buffer(
                buffer, offset,
            )?))
        }
    }

    impl<'a> ::planus::VectorReadInner<'a> for ComRespTypeTaskdRef<'a> {
        type Error = ::planus::Error;
        const STRIDE: usize = 4;

        unsafe fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(buffer, offset).map_err(|error_kind| {
                error_kind.with_error_location(
                    "[ComRespTypeTaskdRef]",
                    "get",
                    buffer.offset_from_start,
                )
            })
        }
    }

    /// # Safety
    /// The planus compiler generates implementations that initialize
    /// the bytes in `write_values`.
    unsafe impl ::planus::VectorWrite<::planus::Offset<ComRespTypeTaskd>> for ComRespTypeTaskd {
        type Value = ::planus::Offset<ComRespTypeTaskd>;
        const STRIDE: usize = 4;
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> Self::Value {
            ::planus::WriteAs::prepare(self, builder)
        }

        #[inline]
        unsafe fn write_values(
            values: &[::planus::Offset<ComRespTypeTaskd>],
            bytes: *mut ::core::mem::MaybeUninit<u8>,
            buffer_position: u32,
        ) {
            let bytes = bytes as *mut [::core::mem::MaybeUninit<u8>; 4];
            for (i, v) in ::core::iter::Iterator::enumerate(values.iter()) {
                ::planus::WriteAsPrimitive::write(
                    v,
                    ::planus::Cursor::new(unsafe { &mut *bytes.add(i) }),
                    buffer_position - (Self::STRIDE * i) as u32,
                );
            }
        }
    }

    impl<'a> ::planus::ReadAsRoot<'a> for ComRespTypeTaskdRef<'a> {
        fn read_as_root(slice: &'a [u8]) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(
                ::planus::SliceWithStartOffset {
                    buffer: slice,
                    offset_from_start: 0,
                },
                0,
            )
            .map_err(|error_kind| {
                error_kind.with_error_location("[ComRespTypeTaskdRef]", "read_as_root", 0)
            })
        }
    }

    /// The table `ComRespTypeMemread`
    ///
    /// Generated from these locations:
    /// * Table `ComRespTypeMemread` in the file `fbs:75`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct ComRespTypeMemread {
        /// The field `is_virt_one` in the table `ComRespTypeMemread`
        pub is_virt_one: ::planus::alloc::vec::Vec<bool>,
        /// The field `read_one` in the table `ComRespTypeMemread`
        pub read_one: ::planus::alloc::vec::Vec<self::CommonMemoryRead>,
    }

    #[allow(clippy::derivable_impls)]
    impl ::core::default::Default for ComRespTypeMemread {
        fn default() -> Self {
            Self {
                is_virt_one: ::core::default::Default::default(),
                read_one: ::core::default::Default::default(),
            }
        }
    }

    impl ComRespTypeMemread {
        /// Creates a [ComRespTypeMemreadBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> ComRespTypeMemreadBuilder<()> {
            ComRespTypeMemreadBuilder(())
        }

        #[allow(clippy::too_many_arguments)]
        pub fn create(
            builder: &mut ::planus::Builder,
            field_is_virt_one: impl ::planus::WriteAs<::planus::Offset<[bool]>>,
            field_read_one: impl ::planus::WriteAs<
                ::planus::Offset<[::planus::Offset<self::CommonMemoryRead>]>,
            >,
        ) -> ::planus::Offset<Self> {
            let prepared_is_virt_one = field_is_virt_one.prepare(builder);
            let prepared_read_one = field_read_one.prepare(builder);

            let mut table_writer: ::planus::table_writer::TableWriter<8> =
                ::core::default::Default::default();
            table_writer.write_entry::<::planus::Offset<[bool]>>(0);
            table_writer
                .write_entry::<::planus::Offset<[::planus::Offset<self::CommonMemoryRead>]>>(1);

            unsafe {
                table_writer.finish(builder, |object_writer| {
                    object_writer.write::<_, _, 4>(&prepared_is_virt_one);
                    object_writer.write::<_, _, 4>(&prepared_read_one);
                });
            }
            builder.current_offset()
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRespTypeMemread>> for ComRespTypeMemread {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRespTypeMemread> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRespTypeMemread>> for ComRespTypeMemread {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRespTypeMemread>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRespTypeMemread> for ComRespTypeMemread {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRespTypeMemread> {
            ComRespTypeMemread::create(builder, &self.is_virt_one, &self.read_one)
        }
    }

    /// Builder for serializing an instance of the [ComRespTypeMemread] type.
    ///
    /// Can be created using the [ComRespTypeMemread::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct ComRespTypeMemreadBuilder<State>(State);

    impl ComRespTypeMemreadBuilder<()> {
        /// Setter for the [`is_virt_one` field](ComRespTypeMemread#structfield.is_virt_one).
        #[inline]
        #[allow(clippy::type_complexity)]
        pub fn is_virt_one<T0>(self, value: T0) -> ComRespTypeMemreadBuilder<(T0,)>
        where
            T0: ::planus::WriteAs<::planus::Offset<[bool]>>,
        {
            ComRespTypeMemreadBuilder((value,))
        }
    }

    impl<T0> ComRespTypeMemreadBuilder<(T0,)> {
        /// Setter for the [`read_one` field](ComRespTypeMemread#structfield.read_one).
        #[inline]
        #[allow(clippy::type_complexity)]
        pub fn read_one<T1>(self, value: T1) -> ComRespTypeMemreadBuilder<(T0, T1)>
        where
            T1: ::planus::WriteAs<::planus::Offset<[::planus::Offset<self::CommonMemoryRead>]>>,
        {
            let (v0,) = self.0;
            ComRespTypeMemreadBuilder((v0, value))
        }
    }

    impl<T0, T1> ComRespTypeMemreadBuilder<(T0, T1)> {
        /// Finish writing the builder to get an [Offset](::planus::Offset) to a serialized [ComRespTypeMemread].
        #[inline]
        pub fn finish(self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRespTypeMemread>
        where
            Self: ::planus::WriteAsOffset<ComRespTypeMemread>,
        {
            ::planus::WriteAsOffset::prepare(&self, builder)
        }
    }

    impl<
            T0: ::planus::WriteAs<::planus::Offset<[bool]>>,
            T1: ::planus::WriteAs<::planus::Offset<[::planus::Offset<self::CommonMemoryRead>]>>,
        > ::planus::WriteAs<::planus::Offset<ComRespTypeMemread>>
        for ComRespTypeMemreadBuilder<(T0, T1)>
    {
        type Prepared = ::planus::Offset<ComRespTypeMemread>;

        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRespTypeMemread> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl<
            T0: ::planus::WriteAs<::planus::Offset<[bool]>>,
            T1: ::planus::WriteAs<::planus::Offset<[::planus::Offset<self::CommonMemoryRead>]>>,
        > ::planus::WriteAsOptional<::planus::Offset<ComRespTypeMemread>>
        for ComRespTypeMemreadBuilder<(T0, T1)>
    {
        type Prepared = ::planus::Offset<ComRespTypeMemread>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRespTypeMemread>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl<
            T0: ::planus::WriteAs<::planus::Offset<[bool]>>,
            T1: ::planus::WriteAs<::planus::Offset<[::planus::Offset<self::CommonMemoryRead>]>>,
        > ::planus::WriteAsOffset<ComRespTypeMemread> for ComRespTypeMemreadBuilder<(T0, T1)>
    {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRespTypeMemread> {
            let (v0, v1) = &self.0;
            ComRespTypeMemread::create(builder, v0, v1)
        }
    }

    /// Reference to a deserialized [ComRespTypeMemread].
    #[derive(Copy, Clone)]
    pub struct ComRespTypeMemreadRef<'a>(#[allow(dead_code)] ::planus::table_reader::Table<'a>);

    impl<'a> ComRespTypeMemreadRef<'a> {
        /// Getter for the [`is_virt_one` field](ComRespTypeMemread#structfield.is_virt_one).
        #[inline]
        pub fn is_virt_one(&self) -> ::planus::Result<::planus::Vector<'a, bool>> {
            self.0
                .access_required(0, "ComRespTypeMemread", "is_virt_one")
        }

        /// Getter for the [`read_one` field](ComRespTypeMemread#structfield.read_one).
        #[inline]
        pub fn read_one(
            &self,
        ) -> ::planus::Result<::planus::Vector<'a, ::planus::Result<self::CommonMemoryReadRef<'a>>>>
        {
            self.0.access_required(1, "ComRespTypeMemread", "read_one")
        }
    }

    impl<'a> ::core::fmt::Debug for ComRespTypeMemreadRef<'a> {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            let mut f = f.debug_struct("ComRespTypeMemreadRef");
            f.field("is_virt_one", &self.is_virt_one());
            f.field("read_one", &self.read_one());
            f.finish()
        }
    }

    impl<'a> ::core::convert::TryFrom<ComRespTypeMemreadRef<'a>> for ComRespTypeMemread {
        type Error = ::planus::Error;

        #[allow(unreachable_code)]
        fn try_from(value: ComRespTypeMemreadRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(Self {
                is_virt_one: value.is_virt_one()?.to_vec()?,
                read_one: value.read_one()?.to_vec_result()?,
            })
        }
    }

    impl<'a> ::planus::TableRead<'a> for ComRespTypeMemreadRef<'a> {
        #[inline]
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            ::core::result::Result::Ok(Self(::planus::table_reader::Table::from_buffer(
                buffer, offset,
            )?))
        }
    }

    impl<'a> ::planus::VectorReadInner<'a> for ComRespTypeMemreadRef<'a> {
        type Error = ::planus::Error;
        const STRIDE: usize = 4;

        unsafe fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(buffer, offset).map_err(|error_kind| {
                error_kind.with_error_location(
                    "[ComRespTypeMemreadRef]",
                    "get",
                    buffer.offset_from_start,
                )
            })
        }
    }

    /// # Safety
    /// The planus compiler generates implementations that initialize
    /// the bytes in `write_values`.
    unsafe impl ::planus::VectorWrite<::planus::Offset<ComRespTypeMemread>> for ComRespTypeMemread {
        type Value = ::planus::Offset<ComRespTypeMemread>;
        const STRIDE: usize = 4;
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> Self::Value {
            ::planus::WriteAs::prepare(self, builder)
        }

        #[inline]
        unsafe fn write_values(
            values: &[::planus::Offset<ComRespTypeMemread>],
            bytes: *mut ::core::mem::MaybeUninit<u8>,
            buffer_position: u32,
        ) {
            let bytes = bytes as *mut [::core::mem::MaybeUninit<u8>; 4];
            for (i, v) in ::core::iter::Iterator::enumerate(values.iter()) {
                ::planus::WriteAsPrimitive::write(
                    v,
                    ::planus::Cursor::new(unsafe { &mut *bytes.add(i) }),
                    buffer_position - (Self::STRIDE * i) as u32,
                );
            }
        }
    }

    impl<'a> ::planus::ReadAsRoot<'a> for ComRespTypeMemreadRef<'a> {
        fn read_as_root(slice: &'a [u8]) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(
                ::planus::SliceWithStartOffset {
                    buffer: slice,
                    offset_from_start: 0,
                },
                0,
            )
            .map_err(|error_kind| {
                error_kind.with_error_location("[ComRespTypeMemreadRef]", "read_as_root", 0)
            })
        }
    }

    /// The table `ComRespTypeNext`
    ///
    /// Generated from these locations:
    /// * Table `ComRespTypeNext` in the file `fbs:76`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct ComRespTypeNext {}

    #[allow(clippy::derivable_impls)]
    impl ::core::default::Default for ComRespTypeNext {
        fn default() -> Self {
            Self {}
        }
    }

    impl ComRespTypeNext {
        /// Creates a [ComRespTypeNextBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> ComRespTypeNextBuilder<()> {
            ComRespTypeNextBuilder(())
        }

        #[allow(clippy::too_many_arguments)]
        pub fn create(builder: &mut ::planus::Builder) -> ::planus::Offset<Self> {
            let table_writer: ::planus::table_writer::TableWriter<4> =
                ::core::default::Default::default();
            unsafe {
                table_writer.finish(builder, |_table_writer| {});
            }
            builder.current_offset()
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRespTypeNext>> for ComRespTypeNext {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRespTypeNext> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRespTypeNext>> for ComRespTypeNext {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRespTypeNext>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRespTypeNext> for ComRespTypeNext {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRespTypeNext> {
            ComRespTypeNext::create(builder)
        }
    }

    /// Builder for serializing an instance of the [ComRespTypeNext] type.
    ///
    /// Can be created using the [ComRespTypeNext::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct ComRespTypeNextBuilder<State>(State);

    impl ComRespTypeNextBuilder<()> {
        /// Finish writing the builder to get an [Offset](::planus::Offset) to a serialized [ComRespTypeNext].
        #[inline]
        pub fn finish(self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRespTypeNext>
        where
            Self: ::planus::WriteAsOffset<ComRespTypeNext>,
        {
            ::planus::WriteAsOffset::prepare(&self, builder)
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRespTypeNext>> for ComRespTypeNextBuilder<()> {
        type Prepared = ::planus::Offset<ComRespTypeNext>;

        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRespTypeNext> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRespTypeNext>> for ComRespTypeNextBuilder<()> {
        type Prepared = ::planus::Offset<ComRespTypeNext>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRespTypeNext>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRespTypeNext> for ComRespTypeNextBuilder<()> {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRespTypeNext> {
            ComRespTypeNext::create(builder)
        }
    }

    /// Reference to a deserialized [ComRespTypeNext].
    #[derive(Copy, Clone)]
    pub struct ComRespTypeNextRef<'a>(#[allow(dead_code)] ::planus::table_reader::Table<'a>);

    impl<'a> ComRespTypeNextRef<'a> {}

    impl<'a> ::core::fmt::Debug for ComRespTypeNextRef<'a> {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            let mut f = f.debug_struct("ComRespTypeNextRef");

            f.finish()
        }
    }

    impl<'a> ::core::convert::TryFrom<ComRespTypeNextRef<'a>> for ComRespTypeNext {
        type Error = ::planus::Error;

        fn try_from(_value: ComRespTypeNextRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(Self {})
        }
    }

    impl<'a> ::planus::TableRead<'a> for ComRespTypeNextRef<'a> {
        #[inline]
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            ::core::result::Result::Ok(Self(::planus::table_reader::Table::from_buffer(
                buffer, offset,
            )?))
        }
    }

    impl<'a> ::planus::VectorReadInner<'a> for ComRespTypeNextRef<'a> {
        type Error = ::planus::Error;
        const STRIDE: usize = 4;

        unsafe fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(buffer, offset).map_err(|error_kind| {
                error_kind.with_error_location(
                    "[ComRespTypeNextRef]",
                    "get",
                    buffer.offset_from_start,
                )
            })
        }
    }

    /// # Safety
    /// The planus compiler generates implementations that initialize
    /// the bytes in `write_values`.
    unsafe impl ::planus::VectorWrite<::planus::Offset<ComRespTypeNext>> for ComRespTypeNext {
        type Value = ::planus::Offset<ComRespTypeNext>;
        const STRIDE: usize = 4;
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> Self::Value {
            ::planus::WriteAs::prepare(self, builder)
        }

        #[inline]
        unsafe fn write_values(
            values: &[::planus::Offset<ComRespTypeNext>],
            bytes: *mut ::core::mem::MaybeUninit<u8>,
            buffer_position: u32,
        ) {
            let bytes = bytes as *mut [::core::mem::MaybeUninit<u8>; 4];
            for (i, v) in ::core::iter::Iterator::enumerate(values.iter()) {
                ::planus::WriteAsPrimitive::write(
                    v,
                    ::planus::Cursor::new(unsafe { &mut *bytes.add(i) }),
                    buffer_position - (Self::STRIDE * i) as u32,
                );
            }
        }
    }

    impl<'a> ::planus::ReadAsRoot<'a> for ComRespTypeNextRef<'a> {
        fn read_as_root(slice: &'a [u8]) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(
                ::planus::SliceWithStartOffset {
                    buffer: slice,
                    offset_from_start: 0,
                },
                0,
            )
            .map_err(|error_kind| {
                error_kind.with_error_location("[ComRespTypeNextRef]", "read_as_root", 0)
            })
        }
    }

    /// The table `ComRespTypeBreak`
    ///
    /// Generated from these locations:
    /// * Table `ComRespTypeBreak` in the file `fbs:77`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct ComRespTypeBreak {}

    #[allow(clippy::derivable_impls)]
    impl ::core::default::Default for ComRespTypeBreak {
        fn default() -> Self {
            Self {}
        }
    }

    impl ComRespTypeBreak {
        /// Creates a [ComRespTypeBreakBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> ComRespTypeBreakBuilder<()> {
            ComRespTypeBreakBuilder(())
        }

        #[allow(clippy::too_many_arguments)]
        pub fn create(builder: &mut ::planus::Builder) -> ::planus::Offset<Self> {
            let table_writer: ::planus::table_writer::TableWriter<4> =
                ::core::default::Default::default();
            unsafe {
                table_writer.finish(builder, |_table_writer| {});
            }
            builder.current_offset()
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRespTypeBreak>> for ComRespTypeBreak {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRespTypeBreak> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRespTypeBreak>> for ComRespTypeBreak {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRespTypeBreak>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRespTypeBreak> for ComRespTypeBreak {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRespTypeBreak> {
            ComRespTypeBreak::create(builder)
        }
    }

    /// Builder for serializing an instance of the [ComRespTypeBreak] type.
    ///
    /// Can be created using the [ComRespTypeBreak::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct ComRespTypeBreakBuilder<State>(State);

    impl ComRespTypeBreakBuilder<()> {
        /// Finish writing the builder to get an [Offset](::planus::Offset) to a serialized [ComRespTypeBreak].
        #[inline]
        pub fn finish(self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRespTypeBreak>
        where
            Self: ::planus::WriteAsOffset<ComRespTypeBreak>,
        {
            ::planus::WriteAsOffset::prepare(&self, builder)
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRespTypeBreak>> for ComRespTypeBreakBuilder<()> {
        type Prepared = ::planus::Offset<ComRespTypeBreak>;

        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRespTypeBreak> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRespTypeBreak>> for ComRespTypeBreakBuilder<()> {
        type Prepared = ::planus::Offset<ComRespTypeBreak>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRespTypeBreak>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRespTypeBreak> for ComRespTypeBreakBuilder<()> {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::Offset<ComRespTypeBreak> {
            ComRespTypeBreak::create(builder)
        }
    }

    /// Reference to a deserialized [ComRespTypeBreak].
    #[derive(Copy, Clone)]
    pub struct ComRespTypeBreakRef<'a>(#[allow(dead_code)] ::planus::table_reader::Table<'a>);

    impl<'a> ComRespTypeBreakRef<'a> {}

    impl<'a> ::core::fmt::Debug for ComRespTypeBreakRef<'a> {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            let mut f = f.debug_struct("ComRespTypeBreakRef");

            f.finish()
        }
    }

    impl<'a> ::core::convert::TryFrom<ComRespTypeBreakRef<'a>> for ComRespTypeBreak {
        type Error = ::planus::Error;

        fn try_from(_value: ComRespTypeBreakRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(Self {})
        }
    }

    impl<'a> ::planus::TableRead<'a> for ComRespTypeBreakRef<'a> {
        #[inline]
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            ::core::result::Result::Ok(Self(::planus::table_reader::Table::from_buffer(
                buffer, offset,
            )?))
        }
    }

    impl<'a> ::planus::VectorReadInner<'a> for ComRespTypeBreakRef<'a> {
        type Error = ::planus::Error;
        const STRIDE: usize = 4;

        unsafe fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(buffer, offset).map_err(|error_kind| {
                error_kind.with_error_location(
                    "[ComRespTypeBreakRef]",
                    "get",
                    buffer.offset_from_start,
                )
            })
        }
    }

    /// # Safety
    /// The planus compiler generates implementations that initialize
    /// the bytes in `write_values`.
    unsafe impl ::planus::VectorWrite<::planus::Offset<ComRespTypeBreak>> for ComRespTypeBreak {
        type Value = ::planus::Offset<ComRespTypeBreak>;
        const STRIDE: usize = 4;
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> Self::Value {
            ::planus::WriteAs::prepare(self, builder)
        }

        #[inline]
        unsafe fn write_values(
            values: &[::planus::Offset<ComRespTypeBreak>],
            bytes: *mut ::core::mem::MaybeUninit<u8>,
            buffer_position: u32,
        ) {
            let bytes = bytes as *mut [::core::mem::MaybeUninit<u8>; 4];
            for (i, v) in ::core::iter::Iterator::enumerate(values.iter()) {
                ::planus::WriteAsPrimitive::write(
                    v,
                    ::planus::Cursor::new(unsafe { &mut *bytes.add(i) }),
                    buffer_position - (Self::STRIDE * i) as u32,
                );
            }
        }
    }

    impl<'a> ::planus::ReadAsRoot<'a> for ComRespTypeBreakRef<'a> {
        fn read_as_root(slice: &'a [u8]) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(
                ::planus::SliceWithStartOffset {
                    buffer: slice,
                    offset_from_start: 0,
                },
                0,
            )
            .map_err(|error_kind| {
                error_kind.with_error_location("[ComRespTypeBreakRef]", "read_as_root", 0)
            })
        }
    }

    /// The table `ComRespTypeModmapValue`
    ///
    /// Generated from these locations:
    /// * Table `ComRespTypeModmapValue` in the file `fbs:78`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct ComRespTypeModmapValue {
        /// The field `type_one` in the table `ComRespTypeModmapValue`
        pub type_one: ::planus::alloc::vec::Vec<self::ComRespTypeModmapType>,
    }

    #[allow(clippy::derivable_impls)]
    impl ::core::default::Default for ComRespTypeModmapValue {
        fn default() -> Self {
            Self {
                type_one: ::core::default::Default::default(),
            }
        }
    }

    impl ComRespTypeModmapValue {
        /// Creates a [ComRespTypeModmapValueBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> ComRespTypeModmapValueBuilder<()> {
            ComRespTypeModmapValueBuilder(())
        }

        #[allow(clippy::too_many_arguments)]
        pub fn create(
            builder: &mut ::planus::Builder,
            field_type_one: impl ::planus::WriteAsUnionVector<self::ComRespTypeModmapType>,
        ) -> ::planus::Offset<Self> {
            let prepared_type_one = field_type_one.prepare(builder);

            let mut table_writer: ::planus::table_writer::TableWriter<8> =
                ::core::default::Default::default();
            table_writer.write_entry::<::planus::Offset<[u8]>>(0);
            table_writer
                .write_entry::<::planus::Offset<[::planus::Offset<self::ComRespTypeModmapType>]>>(
                    1,
                );

            unsafe {
                table_writer.finish(builder, |object_writer| {
                    object_writer.write::<_, _, 4>(&prepared_type_one.tags_offset());
                    object_writer.write::<_, _, 4>(&prepared_type_one.values_offset());
                });
            }
            builder.current_offset()
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRespTypeModmapValue>> for ComRespTypeModmapValue {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRespTypeModmapValue> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRespTypeModmapValue>>
        for ComRespTypeModmapValue
    {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRespTypeModmapValue>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRespTypeModmapValue> for ComRespTypeModmapValue {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRespTypeModmapValue> {
            ComRespTypeModmapValue::create(builder, &self.type_one)
        }
    }

    /// Builder for serializing an instance of the [ComRespTypeModmapValue] type.
    ///
    /// Can be created using the [ComRespTypeModmapValue::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct ComRespTypeModmapValueBuilder<State>(State);

    impl ComRespTypeModmapValueBuilder<()> {
        /// Setter for the [`type_one` field](ComRespTypeModmapValue#structfield.type_one).
        #[inline]
        #[allow(clippy::type_complexity)]
        pub fn type_one<T0>(self, value: T0) -> ComRespTypeModmapValueBuilder<(T0,)>
        where
            T0: ::planus::WriteAsUnionVector<self::ComRespTypeModmapType>,
        {
            ComRespTypeModmapValueBuilder((value,))
        }
    }

    impl<T0> ComRespTypeModmapValueBuilder<(T0,)> {
        /// Finish writing the builder to get an [Offset](::planus::Offset) to a serialized [ComRespTypeModmapValue].
        #[inline]
        pub fn finish(
            self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRespTypeModmapValue>
        where
            Self: ::planus::WriteAsOffset<ComRespTypeModmapValue>,
        {
            ::planus::WriteAsOffset::prepare(&self, builder)
        }
    }

    impl<T0: ::planus::WriteAsUnionVector<self::ComRespTypeModmapType>>
        ::planus::WriteAs<::planus::Offset<ComRespTypeModmapValue>>
        for ComRespTypeModmapValueBuilder<(T0,)>
    {
        type Prepared = ::planus::Offset<ComRespTypeModmapValue>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRespTypeModmapValue> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl<T0: ::planus::WriteAsUnionVector<self::ComRespTypeModmapType>>
        ::planus::WriteAsOptional<::planus::Offset<ComRespTypeModmapValue>>
        for ComRespTypeModmapValueBuilder<(T0,)>
    {
        type Prepared = ::planus::Offset<ComRespTypeModmapValue>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRespTypeModmapValue>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl<T0: ::planus::WriteAsUnionVector<self::ComRespTypeModmapType>>
        ::planus::WriteAsOffset<ComRespTypeModmapValue> for ComRespTypeModmapValueBuilder<(T0,)>
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRespTypeModmapValue> {
            let (v0,) = &self.0;
            ComRespTypeModmapValue::create(builder, v0)
        }
    }

    /// Reference to a deserialized [ComRespTypeModmapValue].
    #[derive(Copy, Clone)]
    pub struct ComRespTypeModmapValueRef<'a>(#[allow(dead_code)] ::planus::table_reader::Table<'a>);

    impl<'a> ComRespTypeModmapValueRef<'a> {
        /// Getter for the [`type_one` field](ComRespTypeModmapValue#structfield.type_one).
        #[inline]
        pub fn type_one(
            &self,
        ) -> ::planus::Result<::planus::UnionVector<'a, self::ComRespTypeModmapTypeRef<'a>>>
        {
            self.0
                .access_union_vector_required(0, "ComRespTypeModmapValue", "type_one")
        }
    }

    impl<'a> ::core::fmt::Debug for ComRespTypeModmapValueRef<'a> {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            let mut f = f.debug_struct("ComRespTypeModmapValueRef");
            f.field("type_one", &self.type_one());
            f.finish()
        }
    }

    impl<'a> ::core::convert::TryFrom<ComRespTypeModmapValueRef<'a>> for ComRespTypeModmapValue {
        type Error = ::planus::Error;

        #[allow(unreachable_code)]
        fn try_from(value: ComRespTypeModmapValueRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(Self {
                type_one: value.type_one()?.to_vec()?,
            })
        }
    }

    impl<'a> ::planus::TableRead<'a> for ComRespTypeModmapValueRef<'a> {
        #[inline]
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            ::core::result::Result::Ok(Self(::planus::table_reader::Table::from_buffer(
                buffer, offset,
            )?))
        }
    }

    impl<'a> ::planus::VectorReadInner<'a> for ComRespTypeModmapValueRef<'a> {
        type Error = ::planus::Error;
        const STRIDE: usize = 4;

        unsafe fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(buffer, offset).map_err(|error_kind| {
                error_kind.with_error_location(
                    "[ComRespTypeModmapValueRef]",
                    "get",
                    buffer.offset_from_start,
                )
            })
        }
    }

    /// # Safety
    /// The planus compiler generates implementations that initialize
    /// the bytes in `write_values`.
    unsafe impl ::planus::VectorWrite<::planus::Offset<ComRespTypeModmapValue>>
        for ComRespTypeModmapValue
    {
        type Value = ::planus::Offset<ComRespTypeModmapValue>;
        const STRIDE: usize = 4;
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> Self::Value {
            ::planus::WriteAs::prepare(self, builder)
        }

        #[inline]
        unsafe fn write_values(
            values: &[::planus::Offset<ComRespTypeModmapValue>],
            bytes: *mut ::core::mem::MaybeUninit<u8>,
            buffer_position: u32,
        ) {
            let bytes = bytes as *mut [::core::mem::MaybeUninit<u8>; 4];
            for (i, v) in ::core::iter::Iterator::enumerate(values.iter()) {
                ::planus::WriteAsPrimitive::write(
                    v,
                    ::planus::Cursor::new(unsafe { &mut *bytes.add(i) }),
                    buffer_position - (Self::STRIDE * i) as u32,
                );
            }
        }
    }

    impl<'a> ::planus::ReadAsRoot<'a> for ComRespTypeModmapValueRef<'a> {
        fn read_as_root(slice: &'a [u8]) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(
                ::planus::SliceWithStartOffset {
                    buffer: slice,
                    offset_from_start: 0,
                },
                0,
            )
            .map_err(|error_kind| {
                error_kind.with_error_location("[ComRespTypeModmapValueRef]", "read_as_root", 0)
            })
        }
    }

    /// The union `ComRespTypeModmapType`
    ///
    /// Generated from these locations:
    /// * Union `ComRespTypeModmapType` in the file `fbs:79`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub enum ComRespTypeModmapType {
        /// The variant of type `ComRespTypeModmapTypeStart` in the union `ComRespTypeModmapType`
        ComRespTypeModmapTypeStart(::planus::alloc::boxed::Box<self::ComRespTypeModmapTypeStart>),

        /// The variant of type `ComRespTypeModmapTypeRetrieve` in the union `ComRespTypeModmapType`
        ComRespTypeModmapTypeRetrieve(
            ::planus::alloc::boxed::Box<self::ComRespTypeModmapTypeRetrieve>,
        ),

        /// The variant of type `ComRespTypeModmapTypeNext` in the union `ComRespTypeModmapType`
        ComRespTypeModmapTypeNext(::planus::alloc::boxed::Box<self::ComRespTypeModmapTypeNext>),

        /// The variant of type `ComRespTypeModmapTypeBreak` in the union `ComRespTypeModmapType`
        ComRespTypeModmapTypeBreak(::planus::alloc::boxed::Box<self::ComRespTypeModmapTypeBreak>),
    }

    impl ComRespTypeModmapType {
        /// Creates a [ComRespTypeModmapTypeBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> ComRespTypeModmapTypeBuilder<::planus::Uninitialized> {
            ComRespTypeModmapTypeBuilder(::planus::Uninitialized)
        }

        #[inline]
        pub fn create_com_resp_type_modmap_type_start(
            builder: &mut ::planus::Builder,
            value: impl ::planus::WriteAsOffset<self::ComRespTypeModmapTypeStart>,
        ) -> ::planus::UnionOffset<Self> {
            ::planus::UnionOffset::new(1, value.prepare(builder).downcast())
        }

        #[inline]
        pub fn create_com_resp_type_modmap_type_retrieve(
            builder: &mut ::planus::Builder,
            value: impl ::planus::WriteAsOffset<self::ComRespTypeModmapTypeRetrieve>,
        ) -> ::planus::UnionOffset<Self> {
            ::planus::UnionOffset::new(2, value.prepare(builder).downcast())
        }

        #[inline]
        pub fn create_com_resp_type_modmap_type_next(
            builder: &mut ::planus::Builder,
            value: impl ::planus::WriteAsOffset<self::ComRespTypeModmapTypeNext>,
        ) -> ::planus::UnionOffset<Self> {
            ::planus::UnionOffset::new(3, value.prepare(builder).downcast())
        }

        #[inline]
        pub fn create_com_resp_type_modmap_type_break(
            builder: &mut ::planus::Builder,
            value: impl ::planus::WriteAsOffset<self::ComRespTypeModmapTypeBreak>,
        ) -> ::planus::UnionOffset<Self> {
            ::planus::UnionOffset::new(4, value.prepare(builder).downcast())
        }
    }

    impl ::planus::WriteAsUnion<ComRespTypeModmapType> for ComRespTypeModmapType {
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> ::planus::UnionOffset<Self> {
            match self {
                Self::ComRespTypeModmapTypeStart(value) => {
                    Self::create_com_resp_type_modmap_type_start(builder, value)
                }
                Self::ComRespTypeModmapTypeRetrieve(value) => {
                    Self::create_com_resp_type_modmap_type_retrieve(builder, value)
                }
                Self::ComRespTypeModmapTypeNext(value) => {
                    Self::create_com_resp_type_modmap_type_next(builder, value)
                }
                Self::ComRespTypeModmapTypeBreak(value) => {
                    Self::create_com_resp_type_modmap_type_break(builder, value)
                }
            }
        }
    }

    impl ::planus::WriteAsOptionalUnion<ComRespTypeModmapType> for ComRespTypeModmapType {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::UnionOffset<Self>> {
            ::core::option::Option::Some(::planus::WriteAsUnion::prepare(self, builder))
        }
    }

    /// Builder for serializing an instance of the [ComRespTypeModmapType] type.
    ///
    /// Can be created using the [ComRespTypeModmapType::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct ComRespTypeModmapTypeBuilder<T>(T);

    impl ComRespTypeModmapTypeBuilder<::planus::Uninitialized> {
        /// Creates an instance of the [`ComRespTypeModmapTypeStart` variant](ComRespTypeModmapType#variant.ComRespTypeModmapTypeStart).
        #[inline]
        pub fn com_resp_type_modmap_type_start<T>(
            self,
            value: T,
        ) -> ComRespTypeModmapTypeBuilder<::planus::Initialized<1, T>>
        where
            T: ::planus::WriteAsOffset<self::ComRespTypeModmapTypeStart>,
        {
            ComRespTypeModmapTypeBuilder(::planus::Initialized(value))
        }

        /// Creates an instance of the [`ComRespTypeModmapTypeRetrieve` variant](ComRespTypeModmapType#variant.ComRespTypeModmapTypeRetrieve).
        #[inline]
        pub fn com_resp_type_modmap_type_retrieve<T>(
            self,
            value: T,
        ) -> ComRespTypeModmapTypeBuilder<::planus::Initialized<2, T>>
        where
            T: ::planus::WriteAsOffset<self::ComRespTypeModmapTypeRetrieve>,
        {
            ComRespTypeModmapTypeBuilder(::planus::Initialized(value))
        }

        /// Creates an instance of the [`ComRespTypeModmapTypeNext` variant](ComRespTypeModmapType#variant.ComRespTypeModmapTypeNext).
        #[inline]
        pub fn com_resp_type_modmap_type_next<T>(
            self,
            value: T,
        ) -> ComRespTypeModmapTypeBuilder<::planus::Initialized<3, T>>
        where
            T: ::planus::WriteAsOffset<self::ComRespTypeModmapTypeNext>,
        {
            ComRespTypeModmapTypeBuilder(::planus::Initialized(value))
        }

        /// Creates an instance of the [`ComRespTypeModmapTypeBreak` variant](ComRespTypeModmapType#variant.ComRespTypeModmapTypeBreak).
        #[inline]
        pub fn com_resp_type_modmap_type_break<T>(
            self,
            value: T,
        ) -> ComRespTypeModmapTypeBuilder<::planus::Initialized<4, T>>
        where
            T: ::planus::WriteAsOffset<self::ComRespTypeModmapTypeBreak>,
        {
            ComRespTypeModmapTypeBuilder(::planus::Initialized(value))
        }
    }

    impl<const N: u8, T> ComRespTypeModmapTypeBuilder<::planus::Initialized<N, T>> {
        /// Finish writing the builder to get an [UnionOffset](::planus::UnionOffset) to a serialized [ComRespTypeModmapType].
        #[inline]
        pub fn finish(
            self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::UnionOffset<ComRespTypeModmapType>
        where
            Self: ::planus::WriteAsUnion<ComRespTypeModmapType>,
        {
            ::planus::WriteAsUnion::prepare(&self, builder)
        }
    }

    impl<T> ::planus::WriteAsUnion<ComRespTypeModmapType>
        for ComRespTypeModmapTypeBuilder<::planus::Initialized<1, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRespTypeModmapTypeStart>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::UnionOffset<ComRespTypeModmapType> {
            ::planus::UnionOffset::new(1, (self.0).0.prepare(builder).downcast())
        }
    }

    impl<T> ::planus::WriteAsOptionalUnion<ComRespTypeModmapType>
        for ComRespTypeModmapTypeBuilder<::planus::Initialized<1, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRespTypeModmapTypeStart>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::UnionOffset<ComRespTypeModmapType>> {
            ::core::option::Option::Some(::planus::WriteAsUnion::prepare(self, builder))
        }
    }
    impl<T> ::planus::WriteAsUnion<ComRespTypeModmapType>
        for ComRespTypeModmapTypeBuilder<::planus::Initialized<2, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRespTypeModmapTypeRetrieve>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::UnionOffset<ComRespTypeModmapType> {
            ::planus::UnionOffset::new(2, (self.0).0.prepare(builder).downcast())
        }
    }

    impl<T> ::planus::WriteAsOptionalUnion<ComRespTypeModmapType>
        for ComRespTypeModmapTypeBuilder<::planus::Initialized<2, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRespTypeModmapTypeRetrieve>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::UnionOffset<ComRespTypeModmapType>> {
            ::core::option::Option::Some(::planus::WriteAsUnion::prepare(self, builder))
        }
    }
    impl<T> ::planus::WriteAsUnion<ComRespTypeModmapType>
        for ComRespTypeModmapTypeBuilder<::planus::Initialized<3, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRespTypeModmapTypeNext>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::UnionOffset<ComRespTypeModmapType> {
            ::planus::UnionOffset::new(3, (self.0).0.prepare(builder).downcast())
        }
    }

    impl<T> ::planus::WriteAsOptionalUnion<ComRespTypeModmapType>
        for ComRespTypeModmapTypeBuilder<::planus::Initialized<3, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRespTypeModmapTypeNext>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::UnionOffset<ComRespTypeModmapType>> {
            ::core::option::Option::Some(::planus::WriteAsUnion::prepare(self, builder))
        }
    }
    impl<T> ::planus::WriteAsUnion<ComRespTypeModmapType>
        for ComRespTypeModmapTypeBuilder<::planus::Initialized<4, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRespTypeModmapTypeBreak>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::UnionOffset<ComRespTypeModmapType> {
            ::planus::UnionOffset::new(4, (self.0).0.prepare(builder).downcast())
        }
    }

    impl<T> ::planus::WriteAsOptionalUnion<ComRespTypeModmapType>
        for ComRespTypeModmapTypeBuilder<::planus::Initialized<4, T>>
    where
        T: ::planus::WriteAsOffset<self::ComRespTypeModmapTypeBreak>,
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::UnionOffset<ComRespTypeModmapType>> {
            ::core::option::Option::Some(::planus::WriteAsUnion::prepare(self, builder))
        }
    }

    /// Reference to a deserialized [ComRespTypeModmapType].
    #[derive(Copy, Clone, Debug)]
    pub enum ComRespTypeModmapTypeRef<'a> {
        ComRespTypeModmapTypeStart(self::ComRespTypeModmapTypeStartRef<'a>),
        ComRespTypeModmapTypeRetrieve(self::ComRespTypeModmapTypeRetrieveRef<'a>),
        ComRespTypeModmapTypeNext(self::ComRespTypeModmapTypeNextRef<'a>),
        ComRespTypeModmapTypeBreak(self::ComRespTypeModmapTypeBreakRef<'a>),
    }

    impl<'a> ::core::convert::TryFrom<ComRespTypeModmapTypeRef<'a>> for ComRespTypeModmapType {
        type Error = ::planus::Error;

        fn try_from(value: ComRespTypeModmapTypeRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(match value {
                ComRespTypeModmapTypeRef::ComRespTypeModmapTypeStart(value) => {
                    Self::ComRespTypeModmapTypeStart(::planus::alloc::boxed::Box::new(
                        ::core::convert::TryFrom::try_from(value)?,
                    ))
                }

                ComRespTypeModmapTypeRef::ComRespTypeModmapTypeRetrieve(value) => {
                    Self::ComRespTypeModmapTypeRetrieve(::planus::alloc::boxed::Box::new(
                        ::core::convert::TryFrom::try_from(value)?,
                    ))
                }

                ComRespTypeModmapTypeRef::ComRespTypeModmapTypeNext(value) => {
                    Self::ComRespTypeModmapTypeNext(::planus::alloc::boxed::Box::new(
                        ::core::convert::TryFrom::try_from(value)?,
                    ))
                }

                ComRespTypeModmapTypeRef::ComRespTypeModmapTypeBreak(value) => {
                    Self::ComRespTypeModmapTypeBreak(::planus::alloc::boxed::Box::new(
                        ::core::convert::TryFrom::try_from(value)?,
                    ))
                }
            })
        }
    }

    impl<'a> ::planus::TableReadUnion<'a> for ComRespTypeModmapTypeRef<'a> {
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            tag: u8,
            field_offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            match tag {
                1 => ::core::result::Result::Ok(Self::ComRespTypeModmapTypeStart(
                    ::planus::TableRead::from_buffer(buffer, field_offset)?,
                )),
                2 => ::core::result::Result::Ok(Self::ComRespTypeModmapTypeRetrieve(
                    ::planus::TableRead::from_buffer(buffer, field_offset)?,
                )),
                3 => ::core::result::Result::Ok(Self::ComRespTypeModmapTypeNext(
                    ::planus::TableRead::from_buffer(buffer, field_offset)?,
                )),
                4 => ::core::result::Result::Ok(Self::ComRespTypeModmapTypeBreak(
                    ::planus::TableRead::from_buffer(buffer, field_offset)?,
                )),
                _ => ::core::result::Result::Err(::planus::errors::ErrorKind::UnknownUnionTag {
                    tag,
                }),
            }
        }
    }

    impl<'a> ::planus::VectorReadUnion<'a> for ComRespTypeModmapTypeRef<'a> {
        const VECTOR_NAME: &'static str = "[ComRespTypeModmapTypeRef]";
    }

    /// The table `ComRespTypeModmapTypeStart`
    ///
    /// Generated from these locations:
    /// * Table `ComRespTypeModmapTypeStart` in the file `fbs:85`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct ComRespTypeModmapTypeStart {}

    #[allow(clippy::derivable_impls)]
    impl ::core::default::Default for ComRespTypeModmapTypeStart {
        fn default() -> Self {
            Self {}
        }
    }

    impl ComRespTypeModmapTypeStart {
        /// Creates a [ComRespTypeModmapTypeStartBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> ComRespTypeModmapTypeStartBuilder<()> {
            ComRespTypeModmapTypeStartBuilder(())
        }

        #[allow(clippy::too_many_arguments)]
        pub fn create(builder: &mut ::planus::Builder) -> ::planus::Offset<Self> {
            let table_writer: ::planus::table_writer::TableWriter<4> =
                ::core::default::Default::default();
            unsafe {
                table_writer.finish(builder, |_table_writer| {});
            }
            builder.current_offset()
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRespTypeModmapTypeStart>>
        for ComRespTypeModmapTypeStart
    {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRespTypeModmapTypeStart> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRespTypeModmapTypeStart>>
        for ComRespTypeModmapTypeStart
    {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRespTypeModmapTypeStart>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRespTypeModmapTypeStart> for ComRespTypeModmapTypeStart {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRespTypeModmapTypeStart> {
            ComRespTypeModmapTypeStart::create(builder)
        }
    }

    /// Builder for serializing an instance of the [ComRespTypeModmapTypeStart] type.
    ///
    /// Can be created using the [ComRespTypeModmapTypeStart::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct ComRespTypeModmapTypeStartBuilder<State>(State);

    impl ComRespTypeModmapTypeStartBuilder<()> {
        /// Finish writing the builder to get an [Offset](::planus::Offset) to a serialized [ComRespTypeModmapTypeStart].
        #[inline]
        pub fn finish(
            self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRespTypeModmapTypeStart>
        where
            Self: ::planus::WriteAsOffset<ComRespTypeModmapTypeStart>,
        {
            ::planus::WriteAsOffset::prepare(&self, builder)
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRespTypeModmapTypeStart>>
        for ComRespTypeModmapTypeStartBuilder<()>
    {
        type Prepared = ::planus::Offset<ComRespTypeModmapTypeStart>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRespTypeModmapTypeStart> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRespTypeModmapTypeStart>>
        for ComRespTypeModmapTypeStartBuilder<()>
    {
        type Prepared = ::planus::Offset<ComRespTypeModmapTypeStart>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRespTypeModmapTypeStart>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRespTypeModmapTypeStart> for ComRespTypeModmapTypeStartBuilder<()> {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRespTypeModmapTypeStart> {
            ComRespTypeModmapTypeStart::create(builder)
        }
    }

    /// Reference to a deserialized [ComRespTypeModmapTypeStart].
    #[derive(Copy, Clone)]
    pub struct ComRespTypeModmapTypeStartRef<'a>(
        #[allow(dead_code)] ::planus::table_reader::Table<'a>,
    );

    impl<'a> ComRespTypeModmapTypeStartRef<'a> {}

    impl<'a> ::core::fmt::Debug for ComRespTypeModmapTypeStartRef<'a> {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            let mut f = f.debug_struct("ComRespTypeModmapTypeStartRef");

            f.finish()
        }
    }

    impl<'a> ::core::convert::TryFrom<ComRespTypeModmapTypeStartRef<'a>>
        for ComRespTypeModmapTypeStart
    {
        type Error = ::planus::Error;

        fn try_from(_value: ComRespTypeModmapTypeStartRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(Self {})
        }
    }

    impl<'a> ::planus::TableRead<'a> for ComRespTypeModmapTypeStartRef<'a> {
        #[inline]
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            ::core::result::Result::Ok(Self(::planus::table_reader::Table::from_buffer(
                buffer, offset,
            )?))
        }
    }

    impl<'a> ::planus::VectorReadInner<'a> for ComRespTypeModmapTypeStartRef<'a> {
        type Error = ::planus::Error;
        const STRIDE: usize = 4;

        unsafe fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(buffer, offset).map_err(|error_kind| {
                error_kind.with_error_location(
                    "[ComRespTypeModmapTypeStartRef]",
                    "get",
                    buffer.offset_from_start,
                )
            })
        }
    }

    /// # Safety
    /// The planus compiler generates implementations that initialize
    /// the bytes in `write_values`.
    unsafe impl ::planus::VectorWrite<::planus::Offset<ComRespTypeModmapTypeStart>>
        for ComRespTypeModmapTypeStart
    {
        type Value = ::planus::Offset<ComRespTypeModmapTypeStart>;
        const STRIDE: usize = 4;
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> Self::Value {
            ::planus::WriteAs::prepare(self, builder)
        }

        #[inline]
        unsafe fn write_values(
            values: &[::planus::Offset<ComRespTypeModmapTypeStart>],
            bytes: *mut ::core::mem::MaybeUninit<u8>,
            buffer_position: u32,
        ) {
            let bytes = bytes as *mut [::core::mem::MaybeUninit<u8>; 4];
            for (i, v) in ::core::iter::Iterator::enumerate(values.iter()) {
                ::planus::WriteAsPrimitive::write(
                    v,
                    ::planus::Cursor::new(unsafe { &mut *bytes.add(i) }),
                    buffer_position - (Self::STRIDE * i) as u32,
                );
            }
        }
    }

    impl<'a> ::planus::ReadAsRoot<'a> for ComRespTypeModmapTypeStartRef<'a> {
        fn read_as_root(slice: &'a [u8]) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(
                ::planus::SliceWithStartOffset {
                    buffer: slice,
                    offset_from_start: 0,
                },
                0,
            )
            .map_err(|error_kind| {
                error_kind.with_error_location("[ComRespTypeModmapTypeStartRef]", "read_as_root", 0)
            })
        }
    }

    /// The table `ComRespTypeModmapTypeRetrieve`
    ///
    /// Generated from these locations:
    /// * Table `ComRespTypeModmapTypeRetrieve` in the file `fbs:86`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct ComRespTypeModmapTypeRetrieve {}

    #[allow(clippy::derivable_impls)]
    impl ::core::default::Default for ComRespTypeModmapTypeRetrieve {
        fn default() -> Self {
            Self {}
        }
    }

    impl ComRespTypeModmapTypeRetrieve {
        /// Creates a [ComRespTypeModmapTypeRetrieveBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> ComRespTypeModmapTypeRetrieveBuilder<()> {
            ComRespTypeModmapTypeRetrieveBuilder(())
        }

        #[allow(clippy::too_many_arguments)]
        pub fn create(builder: &mut ::planus::Builder) -> ::planus::Offset<Self> {
            let table_writer: ::planus::table_writer::TableWriter<4> =
                ::core::default::Default::default();
            unsafe {
                table_writer.finish(builder, |_table_writer| {});
            }
            builder.current_offset()
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRespTypeModmapTypeRetrieve>>
        for ComRespTypeModmapTypeRetrieve
    {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRespTypeModmapTypeRetrieve> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRespTypeModmapTypeRetrieve>>
        for ComRespTypeModmapTypeRetrieve
    {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRespTypeModmapTypeRetrieve>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRespTypeModmapTypeRetrieve> for ComRespTypeModmapTypeRetrieve {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRespTypeModmapTypeRetrieve> {
            ComRespTypeModmapTypeRetrieve::create(builder)
        }
    }

    /// Builder for serializing an instance of the [ComRespTypeModmapTypeRetrieve] type.
    ///
    /// Can be created using the [ComRespTypeModmapTypeRetrieve::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct ComRespTypeModmapTypeRetrieveBuilder<State>(State);

    impl ComRespTypeModmapTypeRetrieveBuilder<()> {
        /// Finish writing the builder to get an [Offset](::planus::Offset) to a serialized [ComRespTypeModmapTypeRetrieve].
        #[inline]
        pub fn finish(
            self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRespTypeModmapTypeRetrieve>
        where
            Self: ::planus::WriteAsOffset<ComRespTypeModmapTypeRetrieve>,
        {
            ::planus::WriteAsOffset::prepare(&self, builder)
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRespTypeModmapTypeRetrieve>>
        for ComRespTypeModmapTypeRetrieveBuilder<()>
    {
        type Prepared = ::planus::Offset<ComRespTypeModmapTypeRetrieve>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRespTypeModmapTypeRetrieve> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRespTypeModmapTypeRetrieve>>
        for ComRespTypeModmapTypeRetrieveBuilder<()>
    {
        type Prepared = ::planus::Offset<ComRespTypeModmapTypeRetrieve>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRespTypeModmapTypeRetrieve>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRespTypeModmapTypeRetrieve>
        for ComRespTypeModmapTypeRetrieveBuilder<()>
    {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRespTypeModmapTypeRetrieve> {
            ComRespTypeModmapTypeRetrieve::create(builder)
        }
    }

    /// Reference to a deserialized [ComRespTypeModmapTypeRetrieve].
    #[derive(Copy, Clone)]
    pub struct ComRespTypeModmapTypeRetrieveRef<'a>(
        #[allow(dead_code)] ::planus::table_reader::Table<'a>,
    );

    impl<'a> ComRespTypeModmapTypeRetrieveRef<'a> {}

    impl<'a> ::core::fmt::Debug for ComRespTypeModmapTypeRetrieveRef<'a> {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            let mut f = f.debug_struct("ComRespTypeModmapTypeRetrieveRef");

            f.finish()
        }
    }

    impl<'a> ::core::convert::TryFrom<ComRespTypeModmapTypeRetrieveRef<'a>>
        for ComRespTypeModmapTypeRetrieve
    {
        type Error = ::planus::Error;

        fn try_from(_value: ComRespTypeModmapTypeRetrieveRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(Self {})
        }
    }

    impl<'a> ::planus::TableRead<'a> for ComRespTypeModmapTypeRetrieveRef<'a> {
        #[inline]
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            ::core::result::Result::Ok(Self(::planus::table_reader::Table::from_buffer(
                buffer, offset,
            )?))
        }
    }

    impl<'a> ::planus::VectorReadInner<'a> for ComRespTypeModmapTypeRetrieveRef<'a> {
        type Error = ::planus::Error;
        const STRIDE: usize = 4;

        unsafe fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(buffer, offset).map_err(|error_kind| {
                error_kind.with_error_location(
                    "[ComRespTypeModmapTypeRetrieveRef]",
                    "get",
                    buffer.offset_from_start,
                )
            })
        }
    }

    /// # Safety
    /// The planus compiler generates implementations that initialize
    /// the bytes in `write_values`.
    unsafe impl ::planus::VectorWrite<::planus::Offset<ComRespTypeModmapTypeRetrieve>>
        for ComRespTypeModmapTypeRetrieve
    {
        type Value = ::planus::Offset<ComRespTypeModmapTypeRetrieve>;
        const STRIDE: usize = 4;
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> Self::Value {
            ::planus::WriteAs::prepare(self, builder)
        }

        #[inline]
        unsafe fn write_values(
            values: &[::planus::Offset<ComRespTypeModmapTypeRetrieve>],
            bytes: *mut ::core::mem::MaybeUninit<u8>,
            buffer_position: u32,
        ) {
            let bytes = bytes as *mut [::core::mem::MaybeUninit<u8>; 4];
            for (i, v) in ::core::iter::Iterator::enumerate(values.iter()) {
                ::planus::WriteAsPrimitive::write(
                    v,
                    ::planus::Cursor::new(unsafe { &mut *bytes.add(i) }),
                    buffer_position - (Self::STRIDE * i) as u32,
                );
            }
        }
    }

    impl<'a> ::planus::ReadAsRoot<'a> for ComRespTypeModmapTypeRetrieveRef<'a> {
        fn read_as_root(slice: &'a [u8]) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(
                ::planus::SliceWithStartOffset {
                    buffer: slice,
                    offset_from_start: 0,
                },
                0,
            )
            .map_err(|error_kind| {
                error_kind.with_error_location(
                    "[ComRespTypeModmapTypeRetrieveRef]",
                    "read_as_root",
                    0,
                )
            })
        }
    }

    /// The table `ComRespTypeModmapTypeNext`
    ///
    /// Generated from these locations:
    /// * Table `ComRespTypeModmapTypeNext` in the file `fbs:87`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct ComRespTypeModmapTypeNext {}

    #[allow(clippy::derivable_impls)]
    impl ::core::default::Default for ComRespTypeModmapTypeNext {
        fn default() -> Self {
            Self {}
        }
    }

    impl ComRespTypeModmapTypeNext {
        /// Creates a [ComRespTypeModmapTypeNextBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> ComRespTypeModmapTypeNextBuilder<()> {
            ComRespTypeModmapTypeNextBuilder(())
        }

        #[allow(clippy::too_many_arguments)]
        pub fn create(builder: &mut ::planus::Builder) -> ::planus::Offset<Self> {
            let table_writer: ::planus::table_writer::TableWriter<4> =
                ::core::default::Default::default();
            unsafe {
                table_writer.finish(builder, |_table_writer| {});
            }
            builder.current_offset()
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRespTypeModmapTypeNext>> for ComRespTypeModmapTypeNext {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRespTypeModmapTypeNext> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRespTypeModmapTypeNext>>
        for ComRespTypeModmapTypeNext
    {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRespTypeModmapTypeNext>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRespTypeModmapTypeNext> for ComRespTypeModmapTypeNext {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRespTypeModmapTypeNext> {
            ComRespTypeModmapTypeNext::create(builder)
        }
    }

    /// Builder for serializing an instance of the [ComRespTypeModmapTypeNext] type.
    ///
    /// Can be created using the [ComRespTypeModmapTypeNext::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct ComRespTypeModmapTypeNextBuilder<State>(State);

    impl ComRespTypeModmapTypeNextBuilder<()> {
        /// Finish writing the builder to get an [Offset](::planus::Offset) to a serialized [ComRespTypeModmapTypeNext].
        #[inline]
        pub fn finish(
            self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRespTypeModmapTypeNext>
        where
            Self: ::planus::WriteAsOffset<ComRespTypeModmapTypeNext>,
        {
            ::planus::WriteAsOffset::prepare(&self, builder)
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRespTypeModmapTypeNext>>
        for ComRespTypeModmapTypeNextBuilder<()>
    {
        type Prepared = ::planus::Offset<ComRespTypeModmapTypeNext>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRespTypeModmapTypeNext> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRespTypeModmapTypeNext>>
        for ComRespTypeModmapTypeNextBuilder<()>
    {
        type Prepared = ::planus::Offset<ComRespTypeModmapTypeNext>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRespTypeModmapTypeNext>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRespTypeModmapTypeNext> for ComRespTypeModmapTypeNextBuilder<()> {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRespTypeModmapTypeNext> {
            ComRespTypeModmapTypeNext::create(builder)
        }
    }

    /// Reference to a deserialized [ComRespTypeModmapTypeNext].
    #[derive(Copy, Clone)]
    pub struct ComRespTypeModmapTypeNextRef<'a>(
        #[allow(dead_code)] ::planus::table_reader::Table<'a>,
    );

    impl<'a> ComRespTypeModmapTypeNextRef<'a> {}

    impl<'a> ::core::fmt::Debug for ComRespTypeModmapTypeNextRef<'a> {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            let mut f = f.debug_struct("ComRespTypeModmapTypeNextRef");

            f.finish()
        }
    }

    impl<'a> ::core::convert::TryFrom<ComRespTypeModmapTypeNextRef<'a>> for ComRespTypeModmapTypeNext {
        type Error = ::planus::Error;

        fn try_from(_value: ComRespTypeModmapTypeNextRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(Self {})
        }
    }

    impl<'a> ::planus::TableRead<'a> for ComRespTypeModmapTypeNextRef<'a> {
        #[inline]
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            ::core::result::Result::Ok(Self(::planus::table_reader::Table::from_buffer(
                buffer, offset,
            )?))
        }
    }

    impl<'a> ::planus::VectorReadInner<'a> for ComRespTypeModmapTypeNextRef<'a> {
        type Error = ::planus::Error;
        const STRIDE: usize = 4;

        unsafe fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(buffer, offset).map_err(|error_kind| {
                error_kind.with_error_location(
                    "[ComRespTypeModmapTypeNextRef]",
                    "get",
                    buffer.offset_from_start,
                )
            })
        }
    }

    /// # Safety
    /// The planus compiler generates implementations that initialize
    /// the bytes in `write_values`.
    unsafe impl ::planus::VectorWrite<::planus::Offset<ComRespTypeModmapTypeNext>>
        for ComRespTypeModmapTypeNext
    {
        type Value = ::planus::Offset<ComRespTypeModmapTypeNext>;
        const STRIDE: usize = 4;
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> Self::Value {
            ::planus::WriteAs::prepare(self, builder)
        }

        #[inline]
        unsafe fn write_values(
            values: &[::planus::Offset<ComRespTypeModmapTypeNext>],
            bytes: *mut ::core::mem::MaybeUninit<u8>,
            buffer_position: u32,
        ) {
            let bytes = bytes as *mut [::core::mem::MaybeUninit<u8>; 4];
            for (i, v) in ::core::iter::Iterator::enumerate(values.iter()) {
                ::planus::WriteAsPrimitive::write(
                    v,
                    ::planus::Cursor::new(unsafe { &mut *bytes.add(i) }),
                    buffer_position - (Self::STRIDE * i) as u32,
                );
            }
        }
    }

    impl<'a> ::planus::ReadAsRoot<'a> for ComRespTypeModmapTypeNextRef<'a> {
        fn read_as_root(slice: &'a [u8]) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(
                ::planus::SliceWithStartOffset {
                    buffer: slice,
                    offset_from_start: 0,
                },
                0,
            )
            .map_err(|error_kind| {
                error_kind.with_error_location("[ComRespTypeModmapTypeNextRef]", "read_as_root", 0)
            })
        }
    }

    /// The table `ComRespTypeModmapTypeBreak`
    ///
    /// Generated from these locations:
    /// * Table `ComRespTypeModmapTypeBreak` in the file `fbs:88`
    #[derive(
        Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash, ::serde::Serialize, ::serde::Deserialize,
    )]
    pub struct ComRespTypeModmapTypeBreak {}

    #[allow(clippy::derivable_impls)]
    impl ::core::default::Default for ComRespTypeModmapTypeBreak {
        fn default() -> Self {
            Self {}
        }
    }

    impl ComRespTypeModmapTypeBreak {
        /// Creates a [ComRespTypeModmapTypeBreakBuilder] for serializing an instance of this table.
        #[inline]
        pub fn builder() -> ComRespTypeModmapTypeBreakBuilder<()> {
            ComRespTypeModmapTypeBreakBuilder(())
        }

        #[allow(clippy::too_many_arguments)]
        pub fn create(builder: &mut ::planus::Builder) -> ::planus::Offset<Self> {
            let table_writer: ::planus::table_writer::TableWriter<4> =
                ::core::default::Default::default();
            unsafe {
                table_writer.finish(builder, |_table_writer| {});
            }
            builder.current_offset()
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRespTypeModmapTypeBreak>>
        for ComRespTypeModmapTypeBreak
    {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRespTypeModmapTypeBreak> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRespTypeModmapTypeBreak>>
        for ComRespTypeModmapTypeBreak
    {
        type Prepared = ::planus::Offset<Self>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRespTypeModmapTypeBreak>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRespTypeModmapTypeBreak> for ComRespTypeModmapTypeBreak {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRespTypeModmapTypeBreak> {
            ComRespTypeModmapTypeBreak::create(builder)
        }
    }

    /// Builder for serializing an instance of the [ComRespTypeModmapTypeBreak] type.
    ///
    /// Can be created using the [ComRespTypeModmapTypeBreak::builder] method.
    #[derive(Debug)]
    #[must_use]
    pub struct ComRespTypeModmapTypeBreakBuilder<State>(State);

    impl ComRespTypeModmapTypeBreakBuilder<()> {
        /// Finish writing the builder to get an [Offset](::planus::Offset) to a serialized [ComRespTypeModmapTypeBreak].
        #[inline]
        pub fn finish(
            self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRespTypeModmapTypeBreak>
        where
            Self: ::planus::WriteAsOffset<ComRespTypeModmapTypeBreak>,
        {
            ::planus::WriteAsOffset::prepare(&self, builder)
        }
    }

    impl ::planus::WriteAs<::planus::Offset<ComRespTypeModmapTypeBreak>>
        for ComRespTypeModmapTypeBreakBuilder<()>
    {
        type Prepared = ::planus::Offset<ComRespTypeModmapTypeBreak>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRespTypeModmapTypeBreak> {
            ::planus::WriteAsOffset::prepare(self, builder)
        }
    }

    impl ::planus::WriteAsOptional<::planus::Offset<ComRespTypeModmapTypeBreak>>
        for ComRespTypeModmapTypeBreakBuilder<()>
    {
        type Prepared = ::planus::Offset<ComRespTypeModmapTypeBreak>;

        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::core::option::Option<::planus::Offset<ComRespTypeModmapTypeBreak>> {
            ::core::option::Option::Some(::planus::WriteAsOffset::prepare(self, builder))
        }
    }

    impl ::planus::WriteAsOffset<ComRespTypeModmapTypeBreak> for ComRespTypeModmapTypeBreakBuilder<()> {
        #[inline]
        fn prepare(
            &self,
            builder: &mut ::planus::Builder,
        ) -> ::planus::Offset<ComRespTypeModmapTypeBreak> {
            ComRespTypeModmapTypeBreak::create(builder)
        }
    }

    /// Reference to a deserialized [ComRespTypeModmapTypeBreak].
    #[derive(Copy, Clone)]
    pub struct ComRespTypeModmapTypeBreakRef<'a>(
        #[allow(dead_code)] ::planus::table_reader::Table<'a>,
    );

    impl<'a> ComRespTypeModmapTypeBreakRef<'a> {}

    impl<'a> ::core::fmt::Debug for ComRespTypeModmapTypeBreakRef<'a> {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            let mut f = f.debug_struct("ComRespTypeModmapTypeBreakRef");

            f.finish()
        }
    }

    impl<'a> ::core::convert::TryFrom<ComRespTypeModmapTypeBreakRef<'a>>
        for ComRespTypeModmapTypeBreak
    {
        type Error = ::planus::Error;

        fn try_from(_value: ComRespTypeModmapTypeBreakRef<'a>) -> ::planus::Result<Self> {
            ::core::result::Result::Ok(Self {})
        }
    }

    impl<'a> ::planus::TableRead<'a> for ComRespTypeModmapTypeBreakRef<'a> {
        #[inline]
        fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::core::result::Result<Self, ::planus::errors::ErrorKind> {
            ::core::result::Result::Ok(Self(::planus::table_reader::Table::from_buffer(
                buffer, offset,
            )?))
        }
    }

    impl<'a> ::planus::VectorReadInner<'a> for ComRespTypeModmapTypeBreakRef<'a> {
        type Error = ::planus::Error;
        const STRIDE: usize = 4;

        unsafe fn from_buffer(
            buffer: ::planus::SliceWithStartOffset<'a>,
            offset: usize,
        ) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(buffer, offset).map_err(|error_kind| {
                error_kind.with_error_location(
                    "[ComRespTypeModmapTypeBreakRef]",
                    "get",
                    buffer.offset_from_start,
                )
            })
        }
    }

    /// # Safety
    /// The planus compiler generates implementations that initialize
    /// the bytes in `write_values`.
    unsafe impl ::planus::VectorWrite<::planus::Offset<ComRespTypeModmapTypeBreak>>
        for ComRespTypeModmapTypeBreak
    {
        type Value = ::planus::Offset<ComRespTypeModmapTypeBreak>;
        const STRIDE: usize = 4;
        #[inline]
        fn prepare(&self, builder: &mut ::planus::Builder) -> Self::Value {
            ::planus::WriteAs::prepare(self, builder)
        }

        #[inline]
        unsafe fn write_values(
            values: &[::planus::Offset<ComRespTypeModmapTypeBreak>],
            bytes: *mut ::core::mem::MaybeUninit<u8>,
            buffer_position: u32,
        ) {
            let bytes = bytes as *mut [::core::mem::MaybeUninit<u8>; 4];
            for (i, v) in ::core::iter::Iterator::enumerate(values.iter()) {
                ::planus::WriteAsPrimitive::write(
                    v,
                    ::planus::Cursor::new(unsafe { &mut *bytes.add(i) }),
                    buffer_position - (Self::STRIDE * i) as u32,
                );
            }
        }
    }

    impl<'a> ::planus::ReadAsRoot<'a> for ComRespTypeModmapTypeBreakRef<'a> {
        fn read_as_root(slice: &'a [u8]) -> ::planus::Result<Self> {
            ::planus::TableRead::from_buffer(
                ::planus::SliceWithStartOffset {
                    buffer: slice,
                    offset_from_start: 0,
                },
                0,
            )
            .map_err(|error_kind| {
                error_kind.with_error_location("[ComRespTypeModmapTypeBreakRef]", "read_as_root", 0)
            })
        }
    }
}
