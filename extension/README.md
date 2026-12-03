# Xmip

Validates a cluster's `cluster.xmip`, its Xmip Applications among its
sections, or an Xmip node configuration through the runtime itself, as you
edit it. Diagnostics appear
on open, change and save; **Xmip: Validate node configuration** prints the
runtime's whole report to the Xmip output channel.

A cluster's one file also opens in the **Xmip cluster designer**
(**Open With...** on any `.xmip` file, or **Xmip: Open in the cluster
designer**), titled by the short name the file declares, with a tooltip
saying the rest: a view per
artifact — Cluster, Node, Party, Module, Receive Port, Receive Location,
Send Port, Send Location, Send Port Group, Prepare, Promote, Demote, Route,
Transformation, Work Process — chosen by kind, then entry, each entry's
values edited in place and what may be set on it offered, every key with
what it means as its tooltip.
A Route is an Xmip Application held in the file: its routes drawn, and a
Subscription's filter edited as rows of property, operator and value in And
and Or groups, with its one line of Xmip's expression language shown as
text (`MessageType = 'Order' and not Amount > 1000`). A Receive Port, a
Receive Location and a Send Port may say `allow_large_message = true`: a
Location or Port that takes large Messages, those over a node's ceiling,
says *takes large Messages* on its box in the routes, and what that means
on hover. Prepare, Promote,
Demote and Transformation are calls to compiled units a Module declares.
The designer and the text editor are two views of one document.

A Receive or Send Location names the secret it presents with
`secret = "<name>"`: the editor suggests the key and its hover, like the
designer, says what it means. The value — a password, a key or a
certificate — is never written in the file; the node's Administration
Database keeps it, set with `xmip secret <name> --set --kind password`,
`Set-XmipSecret` or the GUI's Secrets view. A `secret` that is no secret's
name, and a key a Location does not read, are reported where they are
written. The extension reaches no node, so it suggests no secret's names.

A `.bpmn` file opens in the **Xmip Work Process designer**: a Work Process
drawn in BPMN 2.0 and saved as standard BPMN 2.0 XML with its diagram, so
other BPMN tools open it. Add steps from the palette, drag them, connect
them, and set a step's unit call, batch, Correlation or timer and a
flow's condition in the properties panel; what keeps the design from
compiling is shown on its step. **Compile** writes the Work Process unit
beside the design: the crate a node loads once built, and its `[[modules]]`
entry.

The extension is a shell around `xmip-lsp`, a language server that loads the
runtime's native library and calls the same validation the Xmip desktop tool
calls. Point `xmip.server.path` at the server and `xmip.runtime.library`,
required, at the runtime's library — the full path of
`xmip_core_operate.dll`, `libxmip_core_operate.so` or
`libxmip_core_operate.dylib`; the server looks for no runtime on its own.
Nothing is fetched at run time: everything the extension uses is in its
package.

Source and license: https://github.com/IlleNilsson/xmip-core-gui-vscode
