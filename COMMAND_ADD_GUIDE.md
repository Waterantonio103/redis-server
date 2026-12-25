VALUES/FIELDS TO UPDATE WHEN ADDING/REMOVING/MODIFYING RESP COMMANDS {  
&nbsp;&nbsp;&nbsp;&nbsp;**command_types.rs** -> add command structure  
&nbsp;&nbsp;&nbsp;&nbsp;**command_types.rs** -> `enum CommandType`,  
&nbsp;&nbsp;&nbsp;&nbsp;**command_types.rs** -> `pub const COMMANDS`,
&nbsp;&nbsp;&nbsp;&nbsp;**cmd_packager.rs** -> `fn pkg_blk_str`,  
&nbsp;&nbsp;&nbsp;&nbsp;**response_builder.rs** -> `fn handle_cmd`,  
&nbsp;&nbsp;&nbsp;&nbsp;**response_builder.rs** -> `fn correct_array_structure`,  
&nbsp;&nbsp;&nbsp;&nbsp;**tests** -> create more tests when adding commands  

FOR SUBCOMMANDS :
&nbsp;&nbsp;&nbsp;&nbsp;**command_types.rs** -> add subcommand structure
&nbsp;&nbsp;&nbsp;&nbsp;**command_types.rs** -> `enum SubCommand`,
&nbsp;&nbsp;&nbsp;&nbsp;**command_types.rs** -> `pub const SUBCOMMANDS`,
&nbsp;&nbsp;&nbsp;&nbsp;**command_types.rs** -> `fn handle_subcommands`,
&nbsp;&nbsp;&nbsp;&nbsp;**command_types.rs** -> impl subcommand in command where necessary,
}
