import React, { useState, useEffect } from 'react';
import {
    Table,
    Button,
    Space,
    Tag,
    Modal,
    Form,
    Input,
    Select,
    Switch,
    InputNumber,
    message,
    Popconfirm,
    Card,
    Typography,
    Tooltip,
    Badge,
    Drawer,
    Tabs,
    Row,
    Col,
    Divider,
    Alert,
    Statistic,
    Progress,
    Timeline,
    List,
    Avatar,
    DatePicker,
    TimePicker,
    Upload,
    Switch as AntSwitch,
} from 'antd';
import {
    PlusOutlined,
    EditOutlined,
    DeleteOutlined,
    EyeOutlined,
    ReloadOutlined,
    StopOutlined,
    SafetyOutlined,
    CheckCircleOutlined,
    CloseCircleOutlined,
    ExclamationCircleOutlined,
    UploadOutlined,
    DownloadOutlined,
    SecurityScanOutlined,
    GlobalOutlined,
    LinkOutlined,
    SettingOutlined,
    UserOutlined,
    ClockCircleOutlined,
    WarningOutlined,
    InfoCircleOutlined,
} from '@ant-design/icons';
import styled from 'styled-components';
import { apiService } from '../services/api';

const { Title, Text } = Typography;
const { Option } = Select;
const { TextArea } = Input;

const StyledCard = styled(Card)`
  .ant-card-head {
    border-bottom: 1px solid #f0f0f0;
  }
`;

const ActionColumn = styled.div`
  display: flex;
  gap: 8px;
`;

const Rules = () => {
    const [rules, setRules] = useState([]);
    const [loading, setLoading] = useState(false);
    const [modalVisible, setModalVisible] = useState(false);
    const [drawerVisible, setDrawerVisible] = useState(false);
    const [editingRule, setEditingRule] = useState(null);
    const [selectedRule, setSelectedRule] = useState(null);
    const [form] = Form.useForm();
    const [activeTab, setActiveTab] = useState('basic'); // basic, advanced, ids, nat, acl

    useEffect(() => {
        loadRules();
    }, []);

    const loadRules = async () => {
        try {
            setLoading(true);
            const response = await apiService.getRules();
            setRules(response.data || []);
        } catch (error) {
            message.error('Failed to load rules');
            console.error('Rules loading error:', error);
        } finally {
            setLoading(false);
        }
    };

    const handleAdd = () => {
        setEditingRule(null);
        setModalVisible(true);
        form.resetFields();
    };

    const handleEdit = (rule) => {
        setEditingRule(rule);
        setModalVisible(true);
        form.setFieldsValue({
            id: rule.id,
            name: rule.name,
            action: rule.action,
            enabled: rule.enabled,
            priority: rule.priority,
            description: rule.description,
            source_ip: rule.conditions?.source_ip,
            dest_ip: rule.conditions?.dest_ip,
            source_port: rule.conditions?.source_port,
            dest_port: rule.conditions?.dest_port,
            protocol: rule.conditions?.protocol,
            state: rule.conditions?.state,
        });
    };

    const handleDelete = async (ruleId) => {
        try {
            await apiService.deleteRule(ruleId);
            message.success('Rule deleted successfully');
            loadRules();
        } catch (error) {
            message.error('Failed to delete rule');
            console.error('Rule deletion error:', error);
        }
    };

    const handleSubmit = async (values) => {
        try {
            const ruleData = {
                ...values,
                conditions: {
                    source_ip: values.source_ip,
                    dest_ip: values.dest_ip,
                    source_port: values.source_port,
                    dest_port: values.dest_port,
                    protocol: values.protocol,
                    state: values.state,
                },
            };

            if (editingRule) {
                await apiService.updateRule(editingRule.id, ruleData);
                message.success('Rule updated successfully');
            } else {
                await apiService.addRule(ruleData);
                message.success('Rule added successfully');
            }

            setModalVisible(false);
            loadRules();
        } catch (error) {
            message.error('Failed to save rule');
            console.error('Rule save error:', error);
        }
    };

    const handleView = (rule) => {
        setSelectedRule(rule);
        setDrawerVisible(true);
    };

    const columns = [
        {
            title: 'ID',
            dataIndex: 'id',
            key: 'id',
            width: 120,
            render: (text) => <Text code>{text}</Text>,
        },
        {
            title: 'Name',
            dataIndex: 'name',
            key: 'name',
            render: (text, record) => (
                <Space>
                    <Text strong>{text}</Text>
                    {record.enabled ? (
                        <Badge status="success" text="Active" />
                    ) : (
                        <Badge status="default" text="Inactive" />
                    )}
                </Space>
            ),
        },
        {
            title: 'Action',
            dataIndex: 'action',
            key: 'action',
            width: 100,
            render: (action) => {
                const color = action === 'allow' ? 'green' : action === 'deny' ? 'red' : 'blue';
                const icon = action === 'allow' ? <CheckCircleOutlined /> : action === 'deny' ? <CloseCircleOutlined /> : <ExclamationCircleOutlined />;
                return (
                    <Tag color={color} icon={icon}>
                        {action.toUpperCase()}
                    </Tag>
                );
            },
        },
        {
            title: 'Priority',
            dataIndex: 'priority',
            key: 'priority',
            width: 100,
            sorter: (a, b) => a.priority - b.priority,
            render: (priority) => <Text code>{priority}</Text>,
        },
        {
            title: 'Conditions',
            key: 'conditions',
            render: (_, record) => {
                const conditions = [];
                if (record.conditions?.source_ip) conditions.push('Source IP');
                if (record.conditions?.dest_ip) conditions.push('Dest IP');
                if (record.conditions?.source_port) conditions.push('Source Port');
                if (record.conditions?.dest_port) conditions.push('Dest Port');
                if (record.conditions?.protocol) conditions.push('Protocol');
                if (record.conditions?.state) conditions.push('State');

                return (
                    <Space wrap>
                        {conditions.map((cond, index) => (
                            <Tag key={index} size="small">{cond}</Tag>
                        ))}
                    </Space>
                );
            },
        },
        {
            title: 'Hits',
            dataIndex: 'hits',
            key: 'hits',
            width: 100,
            sorter: (a, b) => a.hits - b.hits,
            render: (hits) => <Text strong>{hits}</Text>,
        },
        {
            title: 'Actions',
            key: 'actions',
            width: 200,
            render: (_, record) => (
                <ActionColumn>
                    <Tooltip title="View Details">
                        <Button
                            type="text"
                            icon={<SafetyOutlined />}
                            onClick={() => handleView(record)}
                        />
                    </Tooltip>
                    <Tooltip title="Edit">
                        <Button
                            type="text"
                            icon={<EditOutlined />}
                            onClick={() => handleEdit(record)}
                        />
                    </Tooltip>
                    <Popconfirm
                        title="Are you sure you want to delete this rule?"
                        description="This action cannot be undone."
                        onConfirm={() => handleDelete(record.id)}
                        okText="Yes"
                        cancelText="No"
                    >
                        <Tooltip title="Delete">
                            <Button
                                type="text"
                                danger
                                icon={<DeleteOutlined />}
                            />
                        </Tooltip>
                    </Popconfirm>
                </ActionColumn>
            ),
        },
    ];

    // Column definitions for different tabs
    const basicColumns = columns;
    const statefulColumns = [
        { title: 'State', dataIndex: 'state', key: 'state', width: 100 },
        { title: 'Source IP', dataIndex: 'source_ip', key: 'source_ip' },
        { title: 'Dest IP', dataIndex: 'dest_ip', key: 'dest_ip' },
        { title: 'Protocol', dataIndex: 'protocol', key: 'protocol', width: 80 },
        { title: 'Duration', dataIndex: 'duration', key: 'duration', width: 100 },
    ];
    const natColumns = [
        { title: 'Type', dataIndex: 'type', key: 'type', width: 100 },
        { title: 'External IP', dataIndex: 'external_ip', key: 'external_ip' },
        { title: 'Internal IP', dataIndex: 'internal_ip', key: 'internal_ip' },
        { title: 'External Port', dataIndex: 'external_port', key: 'external_port' },
        { title: 'Internal Port', dataIndex: 'internal_port', key: 'internal_port' },
    ];
    const aclColumns = [
        { title: 'Type', dataIndex: 'type', key: 'type', width: 100 },
        { title: 'Value', dataIndex: 'value', key: 'value' },
        { title: 'Interface', dataIndex: 'interface', key: 'interface' },
        { title: 'Time Range', dataIndex: 'time_range', key: 'time_range' },
        { title: 'Logging', dataIndex: 'logging', key: 'logging', width: 100 },
    ];
    const applicationColumns = [
        { title: 'Filter Type', dataIndex: 'filter_type', key: 'filter_type', width: 120 },
        { title: 'Pattern', dataIndex: 'pattern', key: 'pattern' },
        { title: 'Action', dataIndex: 'action', key: 'action', width: 100 },
        { title: 'Hits', dataIndex: 'hits', key: 'hits', width: 80 },
    ];
    const idsColumns = [
        { title: 'Type', dataIndex: 'type', key: 'type', width: 120 },
        { title: 'Pattern', dataIndex: 'pattern', key: 'pattern' },
        { title: 'Severity', dataIndex: 'severity', key: 'severity', width: 100 },
        { title: 'Status', dataIndex: 'status', key: 'status', width: 100 },
    ];
    const vpnColumns = [
        { title: 'Type', dataIndex: 'type', key: 'type', width: 100 },
        { title: 'Remote Gateway', dataIndex: 'remote_gateway', key: 'remote_gateway' },
        { title: 'Local Network', dataIndex: 'local_network', key: 'local_network' },
        { title: 'User', dataIndex: 'user', key: 'user' },
        { title: 'Status', dataIndex: 'status', key: 'status', width: 100 },
    ];
    const ddosColumns = [
        { title: 'Attack Type', dataIndex: 'attack_type', key: 'attack_type', width: 120 },
        { title: 'Source IP', dataIndex: 'source_ip', key: 'source_ip' },
        { title: 'Country', dataIndex: 'country', key: 'country' },
        { title: 'Status', dataIndex: 'status', key: 'status', width: 100 },
    ];

    return (
        <StyledCard
            title={
                <Space>
                    <SafetyOutlined />
                    <Title level={4} style={{ margin: 0 }}>Advanced Firewall Rules</Title>
                </Space>
            }
            extra={
                <Space>
                    <Button
                        icon={<ReloadOutlined />}
                        onClick={loadRules}
                        loading={loading}
                    >
                        Refresh
                    </Button>
                    <Button
                        type="primary"
                        icon={<PlusOutlined />}
                        onClick={handleAdd}
                    >
                        Add Rule
                    </Button>
                </Space>
            }
        >
            <Tabs
                activeKey={activeTab}
                onChange={setActiveTab}
                items={[
                    {
                        key: 'basic',
                        label: (
                            <span>
                                <SettingOutlined />
                                Basic Filtering
                            </span>
                        ),
                        children: (
                            <>
                                <Alert
                                    message="Basic packet filtering rules for Layer 3/4 network traffic"
                                    type="info"
                                    showIcon
                                    style={{ marginBottom: 16 }}
                                />
                                <Table
                                    columns={basicColumns}
                                    dataSource={rules.filter(r => r.category === 'basic')}
                                    rowKey="id"
                                    loading={loading}
                                    pagination={{
                                        pageSize: 10,
                                        showSizeChanger: true,
                                        showQuickJumper: true,
                                        showTotal: (total, range) => `${range[0]}-${range[1]} of ${total} rules`,
                                    }}
                                    scroll={{ x: 1200 }}
                                />
                            </>
                        ),
                    },
                    {
                        key: 'stateful',
                        label: (
                            <span>
                                <ClockCircleOutlined />
                                Stateful Inspection
                            </span>
                        ),
                        children: (
                            <>
                                <Alert
                                    message="Stateful inspection tracks connection states and manages return traffic"
                                    type="info"
                                    showIcon
                                    style={{ marginBottom: 16 }}
                                />
                                <Row gutter={[16, 16]}>
                                    <Col span={8}>
                                        <Card>
                                            <Statistic
                                                title="Active Connections"
                                                value={1250}
                                                prefix={<LinkOutlined />}
                                                valueStyle={{ color: '#52c41a' }}
                                            />
                                        </Card>
                                    </Col>
                                    <Col span={8}>
                                        <Card>
                                            <Statistic
                                                title="Session Timeouts"
                                                value={3600}
                                                suffix="seconds"
                                                prefix={<ClockCircleOutlined />}
                                                valueStyle={{ color: '#1890ff' }}
                                            />
                                        </Card>
                                    </Col>
                                    <Col span={8}>
                                        <Card>
                                            <Statistic
                                                title="Return Traffic"
                                                value={890}
                                                prefix={<GlobalOutlined />}
                                                valueStyle={{ color: '#722ed1' }}
                                            />
                                        </Card>
                                    </Col>
                                </Row>
                                <Table
                                    columns={statefulColumns}
                                    dataSource={rules.filter(r => r.category === 'stateful')}
                                    rowKey="id"
                                    loading={loading}
                                    pagination={false}
                                    scroll={{ x: 1200 }}
                                />
                            </>
                        ),
                    },
                    {
                        key: 'nat',
                        label: (
                            <span>
                                <GlobalOutlined />
                                NAT
                            </span>
                        ),
                        children: (
                            <>
                                <Alert
                                    message="Network Address Translation for source and destination NAT"
                                    type="info"
                                    showIcon
                                    style={{ marginBottom: 16 }}
                                />
                                <Row gutter={[16, 16]}>
                                    <Col span={12}>
                                        <Card title="SNAT Statistics">
                                            <Row gutter={16}>
                                                <Col span={12}>
                                                    <Statistic title="Active SNAT" value={45} />
                                                </Col>
                                                <Col span={12}>
                                                    <Statistic title="Port Forwarding" value={12} />
                                                </Col>
                                            </Row>
                                        </Card>
                                    </Col>
                                    <Col span={12}>
                                        <Card title="DNAT Statistics">
                                            <Row gutter={16}>
                                                <Col span={12}>
                                                    <Statistic title="Active DNAT" value={8} />
                                                </Col>
                                                <Col span={12}>
                                                    <Statistic title="1:1 NAT" value={3} />
                                                </Col>
                                            </Row>
                                        </Card>
                                    </Col>
                                </Row>
                                <Table
                                    columns={natColumns}
                                    dataSource={rules.filter(r => r.category === 'nat')}
                                    rowKey="id"
                                    loading={loading}
                                    pagination={false}
                                    scroll={{ x: 1200 }}
                                />
                            </>
                        ),
                    },
                    {
                        key: 'acl',
                        label: (
                            <span>
                                <SecurityScanOutlined />
                                Access Control Lists
                            </span>
                        ),
                        children: (
                            <>
                                <Alert
                                    message="ACL rules for IP, port, time, and interface-based restrictions"
                                    type="info"
                                    showIcon
                                    style={{ marginBottom: 16 }}
                                />
                                <Row gutter={[16, 16]}>
                                    <Col span={8}>
                                        <Card>
                                            <Statistic
                                                title="IP Rules"
                                                value={234}
                                                prefix={<GlobalOutlined />}
                                                valueStyle={{ color: '#1890ff' }}
                                            />
                                        </Card>
                                    </Col>
                                    <Col span={8}>
                                        <Card>
                                            <Statistic
                                                title="Port Rules"
                                                value={156}
                                                prefix={<LinkOutlined />}
                                                valueStyle={{ color: '#52c41a' }}
                                            />
                                        </Card>
                                    </Col>
                                    <Col span={8}>
                                        <Card>
                                            <Statistic
                                                title="Time Rules"
                                                value={89}
                                                prefix={<ClockCircleOutlined />}
                                                valueStyle={{ color: '#722ed1' }}
                                            />
                                        </Card>
                                    </Col>
                                </Row>
                                <Table
                                    columns={aclColumns}
                                    dataSource={rules.filter(r => r.category === 'acl')}
                                    rowKey="id"
                                    loading={loading}
                                    pagination={false}
                                    scroll={{ x: 1200 }}
                                />
                            </>
                        ),
                    },
                    {
                        key: 'application',
                        label: (
                            <span>
                                <InfoCircleOutlined />
                                Application Layer
                            </span>
                        ),
                        children: (
                            <>
                                <Alert
                                    message="Layer 7 filtering for HTTP, DNS, file types, and user agents"
                                    type="info"
                                    showIcon
                                    style={{ marginBottom: 16 }}
                                />
                                <Row gutter={[16, 16]}>
                                    <Col span={12}>
                                        <Card title="HTTP Filtering">
                                            <List
                                                dataSource={[
                                                    { title: 'GET', description: 'Allow GET requests' },
                                                    { title: 'POST', description: 'Allow POST requests' },
                                                    { title: 'PUT', description: 'Allow PUT requests' },
                                                    { title: 'DELETE', description: 'Block DELETE requests' },
                                                ]}
                                            />
                                        </Card>
                                    </Col>
                                    <Col span={12}>
                                        <Card title="URL Categories">
                                            <List
                                                dataSource={[
                                                    { title: 'Social Media', description: 'Blocked' },
                                                    { title: 'Adult Content', description: 'Blocked' },
                                                    { title: 'File Sharing', description: 'Blocked' },
                                                    { title: 'Gaming', description: 'Allowed' },
                                                ]}
                                            />
                                        </Card>
                                    </Col>
                                </Row>
                                <Table
                                    columns={applicationColumns}
                                    dataSource={rules.filter(r => r.category === 'application')}
                                    rowKey="id"
                                    loading={loading}
                                    pagination={false}
                                    scroll={{ x: 1200 }}
                                />
                            </>
                        ),
                    },
                    {
                        key: 'ids',
                        label: (
                            <span>
                                <SecurityScanOutlined />
                                IDS/IPS
                            </span>
                        ),
                        children: (
                            <>
                                <Alert
                                    message="Intrusion Detection and Prevention with signature and anomaly detection"
                                    type="warning"
                                    showIcon
                                    style={{ marginBottom: 16 }}
                                />
                                <Row gutter={[16, 16]}>
                                    <Col span={8}>
                                        <Card title="Detection Statistics">
                                            <Row gutter={16}>
                                                <Col span={12}>
                                                    <Statistic title="Threats Blocked" value={1247} />
                                                </Col>
                                                <Col span={12}>
                                                    <Statistic title="False Positives" value={3} />
                                                </Col>
                                            </Row>
                                        </Card>
                                    </Col>
                                    <Col span={8}>
                                        <Card title="Recent Alerts">
                                            <Timeline>
                                                <Timeline.Item color="red">
                                                    <p>SQL Injection attempt blocked</p>
                                                    <Text type="secondary">2 minutes ago</Text>
                                                </Timeline.Item>
                                                <Timeline.Item color="orange">
                                                    <p>Port scan detected</p>
                                                    <Text type="secondary">5 minutes ago</Text>
                                                </Timeline.Item>
                                                <Timeline.Item color="green">
                                                    <p>Brute force attempt blocked</p>
                                                    <Text type="secondary">10 minutes ago</Text>
                                                </Timeline.Item>
                                            </Timeline>
                                        </Card>
                                    </Col>
                                    <Col span={8}>
                                        <Card title="Protection Status">
                                            <Progress
                                                type="circle"
                                                percent={95}
                                                status="active"
                                                format={() => 'Active'}
                                            />
                                            <Divider />
                                            <Space direction="vertical">
                                                <Text>✅ SQL Injection Protection</Text>
                                                <Text>✅ XSS Protection</Text>
                                                <Text>✅ Port Scan Detection</Text>
                                                <Text>✅ Brute Force Protection</Text>
                                            </Space>
                                        </Card>
                                    </Col>
                                </Row>
                                <Table
                                    columns={idsColumns}
                                    dataSource={rules.filter(r => r.category === 'ids')}
                                    rowKey="id"
                                    loading={loading}
                                    pagination={false}
                                    scroll={{ x: 1200 }}
                                />
                            </>
                        ),
                    },
                    {
                        key: 'vpn',
                        label: (
                            <span>
                                <GlobalOutlined />
                                VPN
                            </span>
                        ),
                        children: (
                            <>
                                <Alert
                                    message="VPN capabilities for IPSec, SSL, and remote access"
                                    type="info"
                                    showIcon
                                    style={{ marginBottom: 16 }}
                                />
                                <Row gutter={[16, 16]}>
                                    <Col span={8}>
                                        <Card title="VPN Connections">
                                            <Statistic
                                                title="Active Tunnels"
                                                value={23}
                                                prefix={<LinkOutlined />}
                                                valueStyle={{ color: '#52c41a' }}
                                            />
                                        </Card>
                                    </Col>
                                    <Col span={8}>
                                        <Card title="Remote Users">
                                            <Statistic
                                                title="Connected Users"
                                                value={156}
                                                prefix={<UserOutlined />}
                                                valueStyle={{ color: '#1890ff' }}
                                            />
                                        </Card>
                                    </Col>
                                    <Col span={8}>
                                        <Card title="Site-to-Site">
                                            <Statistic
                                                title="Active Sites"
                                                value={5}
                                                prefix={<GlobalOutlined />}
                                                valueStyle={{ color: '#722ed1' }}
                                            />
                                        </Card>
                                    </Col>
                                </Row>
                                <Table
                                    columns={vpnColumns}
                                    dataSource={rules.filter(r => r.category === 'vpn')}
                                    rowKey="id"
                                    loading={loading}
                                    pagination={false}
                                    scroll={{ x: 1200 }}
                                />
                            </>
                        ),
                    },
                    {
                        key: 'ddos',
                        label: (
                            <span>
                                <WarningOutlined />
                                DoS Protection
                            </span>
                        ),
                        children: (
                            <>
                                <Alert
                                    message="DoS/DDoS protection with rate limiting and geo-blocking"
                                    type="error"
                                    showIcon
                                    style={{ marginBottom: 16 }}
                                />
                                <Row gutter={[16, 16]}>
                                    <Col span={8}>
                                        <Card title="Attack Statistics">
                                            <Row gutter={16}>
                                                <Col span={12}>
                                                    <Statistic title="Attacks Blocked" value={847} />
                                                </Col>
                                                <Col span={12}>
                                                    <Statistic title="Active IPs" value={12} />
                                                </Col>
                                            </Row>
                                        </Card>
                                    </Col>
                                    <Col span={8}>
                                        <Card title="Rate Limiting">
                                            <Progress
                                                percent={75}
                                                status="active"
                                                format={() => '75% Used'}
                                            />
                                            <Divider />
                                            <Text>1000 requests/minute per IP</Text>
                                            <Text type="secondary">Maximum: 10000/minute</Text>
                                        </Card>
                                    </Col>
                                    <Col span={8}>
                                        <Card title="Geo-Blocking">
                                            <List
                                                dataSource={[
                                                    { title: 'China', description: 'Blocked' },
                                                    { title: 'Russia', description: 'Blocked' },
                                                    { title: 'North Korea', description: 'Blocked' },
                                                    { title: 'United States', description: 'Allowed' },
                                                ]}
                                            />
                                        </Card>
                                    </Col>
                                </Row>
                                <Table
                                    columns={ddosColumns}
                                    dataSource={rules.filter(r => r.category === 'ddos')}
                                    rowKey="id"
                                    loading={loading}
                                    pagination={false}
                                    scroll={{ x: 1200 }}
                                />
                            </>
                        ),
                    },
                ]}
            />
        </StyledCard>
    );
};

export default Rules;
